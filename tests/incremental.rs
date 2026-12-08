use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Layer {
  Index,
  Parse,
  Session,
}

struct Mismatch {
  edit: Edit,
  layer: Layer,
  text: String,
}

impl Mismatch {
  fn new(
    [prefix, removed, inserted, suffix]: &[String; 4],
    layer: Layer,
  ) -> Self {
    Self {
      edit: Edit {
        range: prefix.len()..prefix.len() + removed.len(),
        text: inserted.clone(),
      },
      layer,
      text: format!("{prefix}{removed}{suffix}"),
    }
  }

  fn parts(&self) -> [String; 4] {
    [
      self.text[..self.edit.range.start].into(),
      self.text[self.edit.range.clone()].into(),
      self.edit.text.clone(),
      self.text[self.edit.range.end..].into(),
    ]
  }

  fn reduce(self, example: &Example, sessions: &mut Sessions) -> Self {
    let mut interesting = |parts: &[String; 4]| {
      let mismatch = Self::new(parts, self.layer);
      State::new(example, sessions, &mismatch.text).step(&mismatch.edit)
        == Err(self.layer)
    };

    let mut parts = self.parts();

    if !interesting(&parts) {
      return self;
    }

    'outer: loop {
      for part in 0..parts.len() {
        let chars = parts[part].chars().collect::<Vec<char>>();

        let mut size = chars.len();

        while size > 0 {
          for start in (0..chars.len()).step_by(size) {
            let mut candidate = parts.clone();

            candidate[part] = chars[..start]
              .iter()
              .chain(chars.iter().skip(start + size))
              .collect();

            if interesting(&candidate) {
              parts = candidate;
              continue 'outer;
            }
          }

          size /= 2;
        }
      }

      return Self::new(&parts, self.layer);
    }
  }
}

struct Sessions {
  incremental: Session,
  reference: Session,
}

impl Sessions {
  const URI: &'static str = "file:///foo";

  fn new(example: &Example) -> Self {
    Self {
      incremental: Self::session(example),
      reference: Self::session(example),
    }
  }

  fn open(session: &mut Session, text: &str, version: u64) {
    for message in [
      json!({
        "method": "textDocument/didClose",
        "params": {"textDocument": {"uri": Self::URI}},
      }),
      json!({
        "method": "textDocument/didOpen",
        "params": {
          "textDocument": {
            "languageId": "foo",
            "text": text,
            "uri": Self::URI,
            "version": version,
          },
        },
      }),
    ] {
      session.handle(&message.to_string());
    }
  }

  fn session(example: &Example) -> Session {
    let mut session =
      Session::new(example.grammar().parse::<Language>().unwrap(), ());

    for message in [
      json!({"id": 0, "method": "initialize", "params": {"capabilities": {}}}),
      json!({"method": "initialized", "params": {}}),
    ] {
      session.handle(&message.to_string());
    }

    session
  }
}

struct State<'a> {
  index: Index,
  language: &'a Language,
  parse: Parse,
  sessions: &'a mut Sessions,
  text: String,
  version: u64,
}

impl<'a> State<'a> {
  fn index(language: &Language, parse: &Parse, index: &Index) -> String {
    let visible = index
      .references
      .iter()
      .map(|reference| {
        index
          .visible(language, reference.range.start)
          .iter()
          .map(|definition| definition.name.clone())
          .collect::<Vec<String>>()
      })
      .collect::<Vec<Vec<String>>>();

    let scopes = index
      .scopes
      .iter()
      .map(|scope| (scope.parent, scope.range.clone()))
      .collect::<Vec<(Option<usize>, Range<usize>)>>();

    format!(
      "{:?}\n{:?}\n{:?}\n{scopes:?}\n{visible:?}\n{:?}",
      index.definitions,
      index.imports,
      index.references,
      index.diagnostics(language, parse, |_| false),
    )
  }

  fn new(example: &'a Example, sessions: &'a mut Sessions, text: &str) -> Self {
    let language = example.language();

    let parse = language.parse(text);

    Sessions::open(&mut sessions.incremental, text, 1);

    Sessions::open(&mut sessions.reference, text, 1);

    Self {
      index: Index::new(language, &parse),
      language,
      parse,
      sessions,
      text: text.into(),
      version: 1,
    }
  }

  fn position(text: &str, offset: usize) -> Value {
    let before = &text[..offset];

    let line = before.replace("\r\n", "\n").matches(['\r', '\n']).count();

    let start = before.rfind(['\r', '\n']).map_or(0, |newline| newline + 1);

    json!({
      "character": before[start..].encode_utf16().count(),
      "line": line,
    })
  }

  fn step(&mut self, edit: &Edit) -> Result<(), Layer> {
    let mut text = self.text.clone();

    edit.apply(&mut text);

    let parse = self.language.reparse(&self.parse, edit, &text);

    let full = self.language.parse(&text);

    if parse != full {
      return Err(Layer::Parse);
    }

    let index = self
      .index
      .clone()
      .update(self.language, &self.parse, &parse);

    if Self::index(self.language, &parse, &index)
      != Self::index(self.language, &full, &Index::new(self.language, &full))
    {
      return Err(Layer::Index);
    }

    self.version += 1;

    self.sessions.incremental.handle(
      &json!({
        "method": "textDocument/didChange",
        "params": {
          "contentChanges": [{
            "range": {
              "end": Self::position(&self.text, edit.range.end),
              "start": Self::position(&self.text, edit.range.start),
            },
            "text": edit.text,
          }],
          "textDocument": {"uri": Sessions::URI, "version": self.version},
        },
      })
      .to_string(),
    );

    Sessions::open(&mut self.sessions.reference, &text, self.version);

    let Sessions {
      incremental,
      reference,
    } = &self.sessions;

    if incremental.diagnostics(Sessions::URI)
      != reference.diagnostics(Sessions::URI)
      || incremental.highlights(Sessions::URI)
        != reference.highlights(Sessions::URI)
    {
      return Err(Layer::Session);
    }

    self.index = index;
    self.parse = parse;
    self.text = text;

    Ok(())
  }
}

fn edit(rng: &mut fastrand::Rng, text: &str, snippets: &[String]) -> Edit {
  let boundaries = text
    .char_indices()
    .map(|(offset, _)| offset)
    .chain([text.len()])
    .filter(|offset| {
      !(text[..*offset].ends_with('\r') && text[*offset..].starts_with('\n'))
    })
    .collect::<Vec<usize>>();

  let start = rng.usize(..boundaries.len());

  let end = (start + rng.usize(1..=8)).min(boundaries.len() - 1);

  let snippet = snippets[rng.usize(..snippets.len())].clone();

  let (end, text) = match rng.u8(..3) {
    0 => (start, snippet),
    1 => (end, String::new()),
    _ => (end, snippet),
  };

  Edit {
    range: boundaries[start]..boundaries[end],
    text,
  }
}

fn snippets(language: &Language, texts: &[String]) -> Vec<String> {
  language
    .literals()
    .map(str::to_owned)
    .chain(texts.iter().flat_map(|text| {
      language
        .lex(text)
        .into_iter()
        .map(|lexeme| text[lexeme.range].to_owned())
    }))
    .chain([" ".into(), "\n".into()])
    .collect::<BTreeSet<String>>()
    .into_iter()
    .collect()
}

#[test]
#[ignore = "applies random edits to sampled texts"]
fn incremental() {
  let seed = env::var("INCREMENTAL_SEED")
    .map_or_else(|_| fastrand::u64(..), |seed| seed.parse::<u64>().unwrap());

  let count = env::var("INCREMENTAL_SAMPLES")
    .map_or(100, |count| count.parse::<usize>().unwrap());

  eprintln!("seed {seed}, {count} samples per grammar");

  let mismatches = thread::scope(|scope| {
    EXAMPLES
      .iter()
      .map(|example| {
        scope.spawn(move || {
          let language = example.language();

          let texts = Sampler::new(language, seed, 8)
            .samples(count)
            .into_iter()
            .chain(example.samples())
            .collect::<Vec<String>>();

          let snippets = snippets(language, &texts);

          let mut rng = fastrand::Rng::with_seed(seed);

          let mut sessions = Sessions::new(example);

          let mut mismatches = Vec::new();

          for text in &texts {
            let mut state = State::new(example, &mut sessions, text);

            let mismatch = (0..8).find_map(|_| {
              let edit = edit(&mut rng, &state.text, &snippets);

              let layer = state.step(&edit).err()?;

              Some(Mismatch {
                edit,
                layer,
                text: state.text.clone(),
              })
            });

            let Some(mismatch) = mismatch else {
              continue;
            };

            let mismatch = mismatch.reduce(example, &mut sessions);

            mismatches.push(format!(
              "{} {:?}: {:?} {:?}",
              example.name, mismatch.layer, mismatch.text, mismatch.edit,
            ));
          }

          mismatches
        })
      })
      .collect::<Vec<thread::ScopedJoinHandle<Vec<String>>>>()
      .into_iter()
      .flat_map(|handle| handle.join().unwrap())
      .collect::<Vec<String>>()
  });

  assert_eq!(mismatches, Vec::<String>::new(), "seed {seed}");
}
