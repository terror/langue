use super::*;

const FILES: &str = indoc! {r#"
  grammar foo;
  kind bar: hoisted @export;
  token name = /[a-z]+/;
  token path = /"[^"]*"/;
  trivia space = /\s+/;
  Items = Item*;
  Item @inline = Import | Def | Mod | Use;
  Import = 'import' path @import;
  Def = 'def' name @def(bar);
  Mod @scope = 'mod' name @def(bar, members) '{' Item* '}';
  Use = 'use' name @ref(bar) ('.' name @ref(bar, member))*;
"#};

const GRAMMARS: [(&str, &[&str]); 2] = [
  (
    FILES,
    &[
      "import \"a\" ",
      "import \"c\" ",
      "import \"d/c\" ",
      "import \"../b\" ",
      "def foo ",
      "def bar ",
      "mod foo { ",
      "} ",
      "use foo ",
      "use bar ",
      "use foo.bar ",
      "use foo.foo ",
      "\n",
      "x",
    ],
  ),
  (
    include_str!("../examples/modules.langue"),
    &[
      "import \"a\"; ",
      "import \"c\"; ",
      "import \"d/c\"; ",
      "import \"../b\"; ",
      "module foo { ",
      "} ",
      "fn bar() = 1; ",
      "fn foo(x) = x; ",
      "let x = foo.bar; ",
      "let y = bar(); ",
      "let z = foo.foo.bar; ",
      "\n",
      "(",
      ";",
    ],
  ),
];

const PATHS: [&str; 5] = ["a", "b", "c", "d/c", "d/e"];

const ROOT: &str = "file:///langue/";

#[derive(Debug)]
enum Operation {
  Add { path: String, text: String },
  Edit { edit: Edit, path: String },
  Remove { path: String },
  Rename { from: String, to: String },
}

struct State {
  grammar: &'static str,
  language: Language,
  project: Project<String, Unit>,
  published: BTreeMap<String, Value>,
  report: BTreeMap<String, String>,
  session: Session,
  texts: BTreeMap<String, String>,
  versions: BTreeMap<String, u64>,
}

impl State {
  fn apply(&mut self, operation: Operation) -> BTreeSet<FileId> {
    match operation {
      Operation::Add { path, text } => self.open(&path, text),
      Operation::Edit { edit, path } => self.change(&path, vec![edit]),
      Operation::Remove { path } => self.close(&path),
      Operation::Rename { from, to } => self.rename(&from, &to),
    }
  }

  fn change(&mut self, path: &str, mut edits: Vec<Edit>) -> BTreeSet<FileId> {
    edits.sort_by_key(|edit| Reverse(edit.range.start));

    let text = self.texts.get_mut(path).unwrap();

    let changes = edits
      .iter()
      .map(|edit| {
        let change = json!({
          "range": {
            "end": position(text, edit.range.end),
            "start": position(text, edit.range.start),
          },
          "text": edit.text,
        });

        edit.apply(text);

        change
      })
      .collect::<Vec<Value>>();

    let version = self.versions.get_mut(path).unwrap();

    *version += 1;

    Self::handle(
      &mut self.session,
      &mut self.published,
      &json!({
        "method": "textDocument/didChange",
        "params": {
          "contentChanges": changes,
          "textDocument": {"uri": uri(path), "version": version},
        },
      }),
    );

    let file = self.project.id(&path.into()).unwrap();

    let unit = Unit::new(&self.language, text);

    self.project.update(&self.language, file, |old| *old = unit)
  }

  fn check(&mut self, dirty: &BTreeSet<FileId>) {
    let fresh = Self::fresh(&self.language, &self.texts);

    assert_eq!(
      report(&self.language, &self.project, true),
      report(&self.language, &fresh, true),
    );

    let expected = report(&self.language, &fresh, false);

    let dirty = dirty
      .iter()
      .filter_map(|file| self.project.path(*file))
      .collect::<BTreeSet<&String>>();

    for (path, after) in &expected {
      if self.report.get(path).is_some_and(|before| before != after) {
        assert!(dirty.contains(path), "{path} changed but was not dirty");
      }
    }

    self.report = expected;

    let (reference, published) = self.reference();

    for (path, text) in &self.texts {
      let uri = uri(path);

      assert_eq!(
        self
          .session
          .diagnostics(&uri)
          .map(|(text, _)| text)
          .as_ref(),
        Some(text),
      );

      assert_eq!(self.published.get(path), published.get(path), "{uri}");

      assert_eq!(
        self.session.highlights(&uri),
        reference.highlights(&uri),
        "{uri}",
      );
    }
  }

  fn close(&mut self, path: &str) -> BTreeSet<FileId> {
    self.texts.remove(path);

    self.versions.remove(path);

    Self::handle(
      &mut self.session,
      &mut self.published,
      &json!({
        "method": "textDocument/didClose",
        "params": {"textDocument": {"uri": uri(path)}},
      }),
    );

    self.published.remove(path);

    let file = self.project.id(&path.into()).unwrap();

    self.project.remove(file).unwrap().1
  }

  fn fresh(
    language: &Language,
    texts: &BTreeMap<String, String>,
  ) -> Project<String, Unit> {
    let mut project =
      Project::new(language, |base: &String, path| Some(join(base, path)));

    for (path, text) in texts {
      project.insert(language, path.clone(), Unit::new(language, text));
    }

    project
  }

  fn handle(
    session: &mut Session,
    published: &mut BTreeMap<String, Value>,
    message: &Value,
  ) -> Vec<Value> {
    let messages = session
      .handle(&message.to_string())
      .iter()
      .map(|message| serde_json::from_str::<Value>(message).unwrap())
      .collect::<Vec<Value>>();

    for message in &messages {
      if message["method"] == "textDocument/publishDiagnostics" {
        let uri = message["params"]["uri"].as_str().unwrap();

        published.insert(
          uri.strip_prefix(ROOT).unwrap().into(),
          message["params"]["diagnostics"].clone(),
        );
      }
    }

    messages
  }

  fn new(grammar: &'static str) -> Self {
    let language = grammar.parse::<Language>().unwrap();

    Self {
      grammar,
      project: Self::fresh(&language, &BTreeMap::new()),
      language,
      published: BTreeMap::new(),
      report: BTreeMap::new(),
      session: Self::session(grammar),
      texts: BTreeMap::new(),
      versions: BTreeMap::new(),
    }
  }

  fn open(&mut self, path: &str, text: String) -> BTreeSet<FileId> {
    Self::handle(
      &mut self.session,
      &mut self.published,
      &json!({
        "method": "textDocument/didOpen",
        "params": {
          "textDocument": {
            "languageId": "foo",
            "text": text,
            "uri": uri(path),
            "version": 1,
          },
        },
      }),
    );

    let unit = Unit::new(&self.language, &text);

    self.texts.insert(path.into(), text);

    self.versions.insert(path.into(), 1);

    self.project.insert(&self.language, path.into(), unit).1
  }

  fn reference(&self) -> (Session, BTreeMap<String, Value>) {
    let mut session = Self::session(self.grammar);

    let mut published = BTreeMap::new();

    for (path, text) in &self.texts {
      Self::handle(
        &mut session,
        &mut published,
        &json!({
          "method": "textDocument/didOpen",
          "params": {
            "textDocument": {
              "languageId": "foo",
              "text": text,
              "uri": uri(path),
              "version": self.versions[path],
            },
          },
        }),
      );
    }

    (session, published)
  }

  fn rename(&mut self, from: &str, to: &str) -> BTreeSet<FileId> {
    let response = Self::handle(
      &mut self.session,
      &mut self.published,
      &json!({
        "id": 1,
        "method": "workspace/willRenameFiles",
        "params": {"files": [{"newUri": uri(to), "oldUri": uri(from)}]},
      }),
    );

    let mut dirty = BTreeSet::new();

    let changes = response[0]["result"]["changes"].as_object().cloned();

    for (uri, edits) in changes.unwrap_or_default() {
      let edits = edits
        .as_array()
        .unwrap()
        .iter()
        .map(|edit| {
          let text = &self.texts[uri.strip_prefix(ROOT).unwrap()];

          Edit {
            range: offset(text, &edit["range"]["start"])
              ..offset(text, &edit["range"]["end"]),
            text: edit["newText"].as_str().unwrap().into(),
          }
        })
        .collect();

      dirty.extend(self.change(uri.strip_prefix(ROOT).unwrap(), edits));
    }

    let text = self.texts[from].clone();

    dirty.extend(self.close(from));

    dirty.extend(self.open(to, text));

    dirty
  }

  fn session(grammar: &str) -> Session {
    let mut session = Session::new(grammar.parse::<Language>().unwrap(), ());

    for message in [
      json!({"id": 0, "method": "initialize", "params": {"capabilities": {}}}),
      json!({"method": "initialized", "params": {}}),
    ] {
      session.handle(&message.to_string());
    }

    session
  }
}

struct Unit {
  index: Index,
  parse: Parse,
}

impl AsRef<Index> for Unit {
  fn as_ref(&self) -> &Index {
    &self.index
  }
}

impl Unit {
  fn new(language: &Language, text: &str) -> Self {
    let parse = language.parse(text);

    Self {
      index: Index::new(language, &parse),
      parse,
    }
  }
}

fn draw(tc: &TestCase, max: usize) -> usize {
  tc.draw(generators::integers::<usize>().max_value(max))
}

fn join(base: &str, path: &str) -> String {
  let mut components = base.split('/').collect::<Vec<&str>>();

  components.pop();

  for component in path.split('/') {
    match component {
      "" | "." => {}
      ".." => {
        components.pop();
      }
      component => components.push(component),
    }
  }

  components.join("/")
}

fn offset(text: &str, position: &Value) -> usize {
  let line = usize::try_from(position["line"].as_u64().unwrap()).unwrap();

  let character =
    usize::try_from(position["character"].as_u64().unwrap()).unwrap();

  text
    .split_inclusive('\n')
    .take(line)
    .map(str::len)
    .sum::<usize>()
    + character
}

fn operation(
  tc: &TestCase,
  pieces: &[&str],
  texts: &BTreeMap<String, String>,
) -> Option<Operation> {
  let open = texts.keys().cloned().collect::<Vec<String>>();

  let closed = PATHS
    .iter()
    .map(|path| (*path).to_owned())
    .filter(|path| !texts.contains_key(path))
    .collect::<Vec<String>>();

  let pick = |paths: &[String]| {
    (!paths.is_empty()).then(|| paths[draw(tc, paths.len() - 1)].clone())
  };

  match draw(tc, 3) {
    0 => Some(Operation::Add {
      path: pick(&closed)?,
      text: text(tc, pieces, 8),
    }),
    1 => {
      let path = pick(&open)?;

      let a = draw(tc, texts[&path].len());

      let b = draw(tc, texts[&path].len());

      Some(Operation::Edit {
        edit: Edit {
          range: a.min(b)..a.max(b),
          text: text(tc, pieces, 3),
        },
        path,
      })
    }
    2 => Some(Operation::Remove { path: pick(&open)? }),
    _ => Some(Operation::Rename {
      from: pick(&open)?,
      to: pick(&closed)?,
    }),
  }
}

fn position(text: &str, offset: usize) -> Value {
  let before = &text[..offset];

  json!({
    "character": offset - before.rfind('\n').map_or(0, |newline| newline + 1),
    "line": before.matches('\n').count(),
  })
}

fn report(
  language: &Language,
  project: &Project<String, Unit>,
  exact: bool,
) -> BTreeMap<String, String> {
  project
    .iter()
    .map(|(file, path, unit)| {
      let located = |(file, definition): (FileId, usize)| {
        if exact {
          return format!("{:?} {definition}", project.path(file));
        }

        let data = &project.get(file).unwrap().index.definitions[definition];

        format!("{:?} {} {}", project.path(file), data.name, data.kind)
      };

      let resolutions = unit
        .index
        .references
        .iter()
        .map(|reference| project.resolve(file, reference).map(located))
        .collect::<Vec<Option<String>>>();

      let mut visible = project
        .visible(file)
        .into_iter()
        .map(located)
        .collect::<Vec<String>>();

      if !exact {
        visible.sort();
        visible.dedup();
      }

      let imports = project.imports(file).collect::<Vec<&String>>();

      let undefined =
        unit.index.diagnostics(language, &unit.parse, |reference| {
          project.resolve(file, reference).is_some()
        });

      let diagnostics = project
        .diagnostics(language, file, &unit.parse)
        .into_iter()
        .map(|mut diagnostic| {
          let files = diagnostic
            .labels
            .iter_mut()
            .map(|label| {
              let file = label.file.take()?;

              if !exact {
                label.range = 0..0;
              }

              project.path(file).cloned()
            })
            .collect::<Vec<Option<String>>>();

          (diagnostic, files)
        })
        .collect::<Vec<(Diagnostic, Vec<Option<String>>)>>();

      (
        path.clone(),
        format!(
          "{resolutions:?}\n{visible:?}\n{imports:?}\n{undefined:?}\n{diagnostics:?}"
        ),
      )
    })
    .collect()
}

fn text(tc: &TestCase, pieces: &[&str], max: usize) -> String {
  (0..draw(tc, max))
    .map(|_| pieces[draw(tc, pieces.len() - 1)])
    .collect()
}

fn uri(path: &str) -> String {
  format!("{ROOT}{path}")
}

#[hegel::test(test_cases = 1000)]
#[ignore = "applies random edits, additions, removals, and renames to projects"]
fn project(tc: TestCase) {
  let (grammar, pieces) = GRAMMARS[draw(&tc, GRAMMARS.len() - 1)];

  let mut state = State::new(grammar);

  for _ in 0..=draw(&tc, 12) {
    let Some(operation) = operation(&tc, pieces, &state.texts) else {
      continue;
    };

    tc.note(&format!("{operation:?}"));

    let dirty = state.apply(operation);

    state.check(&dirty);
  }
}
