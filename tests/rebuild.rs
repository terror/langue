use super::*;

macro_rules! api {
  ($name:literal, $module:ident) => {
    Api {
      children: accessors::$module::children,
      language: accessors::$module::language,
      name: $name,
      rebuild: accessors::$module::rebuild,
      rebuilt: accessors::$module::REBUILT,
    }
  };
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Violation {
  Build,
  Shape,
  Unreachable,
}

struct Api {
  children: fn(SyntaxNode) -> Option<Vec<SyntaxElement>>,
  language: fn() -> &'static Language,
  name: &'static str,
  rebuild: fn(SyntaxNode) -> Option<SyntaxNode>,
  rebuilt: &'static [SyntaxKind],
}

const APIS: &[Api] = &[
  api!("graphql", graphql),
  api!("ini", ini),
  api!("json", json),
  api!("just", just),
  api!("langue", grammar),
  api!("lua", lua),
  api!("modules", modules),
  api!("python", python),
  api!("queries", queries),
  api!("sql", sql),
  api!("struk", struk),
  api!("toml", toml),
];

const KNOWN: &[(&str, &str, Violation, &str)] = &[
  (
    "graphql",
    "Implements",
    Violation::Shape,
    "interface Foo implements & Bar {}",
  ),
  (
    "graphql",
    "ListType",
    Violation::Shape,
    "type Foo { bar: [Baz]! }",
  ),
  (
    "graphql",
    "NamedType",
    Violation::Shape,
    "type Foo { bar: Baz! }",
  ),
  ("graphql", "Union", Violation::Shape, "union Foo = | Bar"),
  ("ini", "Property", Violation::Build, "foo=bar \n"),
  (
    "just",
    "Interpolation",
    Violation::Build,
    "foo:\n  {{bar}}\n",
  ),
  (
    "just",
    "Setting",
    Violation::Unreachable,
    "set foo := [bar]\n",
  ),
  ("langue", "Group", Violation::Shape, "Foo = (| Bar);"),
  ("langue", "Rule", Violation::Shape, "Foo = | Bar;"),
  ("lua", "Return", Violation::Shape, "return;"),
  ("python", "Arguments", Violation::Shape, "foo(bar,)\n"),
  (
    "python",
    "Block",
    Violation::Build,
    "def foo():\n    pass\n",
  ),
  (
    "python",
    "Def",
    Violation::Build,
    "def foo():\n    bar\n    baz\n",
  ),
  (
    "python",
    "Elif",
    Violation::Build,
    "if foo:\n    pass\nelif bar:\n    baz\n    qux\n",
  ),
  (
    "python",
    "Else",
    Violation::Build,
    "if foo:\n    pass\nelse:\n    baz\n    qux\n",
  ),
  (
    "python",
    "File",
    Violation::Build,
    "def foo():\n      pass\nbar\n",
  ),
  ("python", "File", Violation::Shape, "return\nfoo\n"),
  (
    "python",
    "For",
    Violation::Build,
    "for foo in bar:\n    baz\n    qux\n",
  ),
  (
    "python",
    "Parameters",
    Violation::Shape,
    "def foo(bar,):\n    pass\n",
  ),
  (
    "python",
    "While",
    Violation::Build,
    "while foo:\n    bar\n    baz\n",
  ),
  ("queries", "Sql", Violation::Build, "query foo = ` bar `;"),
  ("queries", "Sql", Violation::Shape, "query foo = ``;"),
];

#[derive(Default)]
struct Structure {
  accessors: BTreeMap<String, bool>,
  constructor: Option<(String, Vec<String>)>,
  kind: bool,
  setters: Vec<(String, bool)>,
}

impl Structure {
  fn children(&self, name: &str) -> Option<String> {
    if self.accessors.is_empty() {
      return None;
    }

    let extends = self
      .accessors
      .keys()
      .map(|accessor| {
        format!("      elements.extend(node.{accessor}().map(Into::into));\n")
      })
      .collect::<Vec<String>>()
      .concat();

    Some(format!(
      "    {name}::KIND => {{\n      let node = {name}::cast(node)?;\n\n      let mut elements = Vec::<::langue::SyntaxElement>::new();\n\n{extends}\n      Some(elements)\n    }}\n"
    ))
  }

  fn gaps(&self, name: &str) -> Vec<String> {
    let Some((_, required)) = &self.constructor else {
      return Vec::new();
    };

    required
      .iter()
      .map(|parameter| (parameter, false))
      .chain(self.setters.iter().map(|(setter, many)| (setter, *many)))
      .filter(|(parameter, many)| {
        self.accessors.get(parameter.as_str()) != Some(many)
      })
      .map(|(parameter, _)| format!("{name}::{parameter}"))
      .collect()
  }

  fn rebuild(&self, name: &str) -> Option<String> {
    let (method, required) = self.constructor.as_ref()?;

    let arguments = required
      .iter()
      .map(|parameter| format!("node.{parameter}()?"))
      .collect::<Vec<String>>()
      .join(", ");

    if method == "new" && required.is_empty() {
      return Some(format!(
        "    {name}::KIND => {name}::new().map(|node| node.syntax().clone()),\n"
      ));
    }

    if method == "new" {
      return Some(format!(
        "    {name}::KIND => {{\n      let node = {name}::cast(node)?;\n\n      {name}::new({arguments}).map(|node| node.syntax().clone())\n    }}\n"
      ));
    }

    let setters = self
      .setters
      .iter()
      .map(|(setter, many)| {
        if *many {
          format!("\n      let builder = builder.{setter}(node.{setter}());\n")
        } else {
          format!(
            "\n      let builder = match node.{setter}() {{\n        Some(value) => builder.{setter}(value),\n        None => builder,\n      }};\n"
          )
        }
      })
      .collect::<Vec<String>>()
      .concat();

    Some(format!(
      "    {name}::KIND => {{\n      let node = {name}::cast(node)?;\n\n      let builder = {name}::build({arguments});\n{setters}\n      builder.finish().map(|node| node.syntax().clone())\n    }}\n"
    ))
  }
}

fn check(api: &Api, text: &str) -> BTreeSet<(Violation, SyntaxKind)> {
  let language = (api.language)();

  let parse = language.parse(text);

  if !parse.errors.is_empty() {
    return BTreeSet::new();
  }

  let mut violations = BTreeSet::new();

  for node in parse.syntax().descendants() {
    if let Some(elements) = (api.children)(node.clone())
      && node
        .children()
        .any(|child| !elements.contains(&SyntaxElement::Node(child)))
    {
      violations.insert((Violation::Unreachable, node.kind()));
    }

    if !api.rebuilt.contains(&node.kind()) {
      continue;
    }

    match (api.rebuild)(node.clone()) {
      None => {
        violations.insert((Violation::Build, node.kind()));
      }
      Some(rebuilt) => {
        if roundtrip::shape(language, &rebuilt)
          != roundtrip::shape(language, &node)
        {
          violations.insert((Violation::Shape, node.kind()));
        }
      }
    }
  }

  violations
}

fn generate(syntax: &str) -> (String, Vec<String>) {
  let accessor = Regex::new(
    r"^  pub fn ((?:r#)?\w+)\(&self\) -> (?:Option<.+>|(impl Iterator<.+>)) \{$",
  )
  .unwrap();

  let constructor = Regex::new(r"^  pub fn (build|new)\(").unwrap();

  let implementation = Regex::new(r"^impl (\w+) \{$").unwrap();

  let parameter = Regex::new(r"(\w+): impl ").unwrap();

  let setter =
    Regex::new(r"^  pub fn (\w+)\(mut self, \w+: (impl IntoIterator<)?")
      .unwrap();

  let mut structures = BTreeMap::<String, Structure>::new();

  let mut current = None::<(String, bool)>;

  let mut lines = syntax.lines();

  while let Some(line) = lines.next() {
    if line == "}" {
      current = None;
      continue;
    }

    if let Some(captures) = implementation.captures(line) {
      let name = &captures[1];

      current = match name.strip_suffix("Builder") {
        Some(owner) if structures.contains_key(owner) => {
          Some((owner.to_owned(), true))
        }
        _ => Some((name.to_owned(), false)),
      };

      continue;
    }

    let Some((name, builder)) = &current else {
      continue;
    };

    let structure = structures.entry(name.clone()).or_default();

    if *builder {
      if let Some(captures) = setter.captures(line)
        && &captures[1] != "finish"
      {
        structure
          .setters
          .push((captures[1].to_owned(), captures.get(2).is_some()));
      }

      continue;
    }

    if line.starts_with("  pub const KIND: ") {
      structure.kind = true;
    } else if let Some(captures) = accessor.captures(line) {
      structure
        .accessors
        .insert(captures[1].to_owned(), captures.get(2).is_some());
    } else if let Some(captures) = constructor.captures(line) {
      let mut signature = line.to_owned();

      while !signature.contains(") -> ") {
        signature.push_str(lines.next().unwrap());
      }

      structure.constructor = Some((
        captures[1].to_owned(),
        parameter
          .captures_iter(&signature)
          .map(|captures| captures[1].to_owned())
          .collect(),
      ));
    }
  }

  let structures = structures
    .into_iter()
    .filter(|(_, structure)| structure.kind)
    .collect::<Vec<(String, Structure)>>();

  let children = structures
    .iter()
    .filter_map(|(name, structure)| structure.children(name))
    .collect::<Vec<String>>()
    .concat();

  let empty = structures
    .iter()
    .filter(|(_, structure)| structure.accessors.is_empty())
    .map(|(name, _)| format!("{name}::KIND"))
    .collect::<Vec<String>>();

  let empty = if empty.is_empty() {
    String::new()
  } else {
    format!("    {} => Some(Vec::new()),\n", empty.join(" | "))
  };

  let rebuilds = structures
    .iter()
    .filter_map(|(name, structure)| structure.rebuild(name))
    .collect::<Vec<String>>()
    .concat();

  let rebuilt = structures
    .iter()
    .filter(|(_, structure)| structure.constructor.is_some())
    .map(|(name, _)| format!("  {name}::KIND,\n"))
    .collect::<Vec<String>>()
    .concat();

  let gaps = structures
    .iter()
    .flat_map(|(name, structure)| structure.gaps(name))
    .collect();

  (
    format!(
      "pub const REBUILT: &[::langue::SyntaxKind] = &[\n{rebuilt}];\n\npub fn children(node: ::langue::SyntaxNode) -> Option<Vec<::langue::SyntaxElement>> {{\n  match node.kind() {{\n{children}{empty}    _ => None,\n  }}\n}}\n\npub fn rebuild(node: ::langue::SyntaxNode) -> Option<::langue::SyntaxNode> {{\n  match node.kind() {{\n{rebuilds}    _ => None,\n  }}\n}}\n"
    ),
    gaps,
  )
}

const GAPS: &[(&str, &str)] = &[("nix", "String::quote")];

#[test]
fn current() {
  for example in EXAMPLES {
    let syntax = Backend::Rust
      .generate(example.grammar(), None)
      .unwrap()
      .into_iter()
      .find(|artifact| artifact.path == Path::new("syntax.rs"))
      .unwrap()
      .contents;

    let (rebuild, gaps) = generate(&syntax);

    assert_eq!(
      gaps,
      GAPS
        .iter()
        .filter(|(name, _)| *name == example.name)
        .map(|(_, gap)| gap.to_string())
        .collect::<Vec<String>>(),
      "{}",
      example.name,
    );

    assert_file(&format!("tests/rebuild/{}.rs", example.name), &rebuild);
  }
}

#[test]
fn known() {
  let unreproduced = KNOWN
    .iter()
    .filter(|(name, kind, violation, text)| {
      let api = APIS.iter().find(|api| api.name == *name).unwrap();

      let kind = (api.language)().kind(kind).unwrap();

      !check(api, text).contains(&(*violation, kind))
    })
    .collect::<Vec<&(&str, &str, Violation, &str)>>();

  assert_eq!(unreproduced, Vec::<&(&str, &str, Violation, &str)>::new());
}

#[test]
#[ignore = "rebuilds sampled nodes with generated builders"]
fn rebuild() {
  let seed = env::var("REBUILD_SEED")
    .map_or_else(|_| fastrand::u64(..), |seed| seed.parse::<u64>().unwrap());

  let count = env::var("REBUILD_SAMPLES")
    .map_or(100, |count| count.parse::<usize>().unwrap());

  eprintln!("seed {seed}, {count} samples per grammar");

  let violations = thread::scope(|scope| {
    APIS
      .iter()
      .map(|api| {
        scope.spawn(move || {
          let language = (api.language)();

          let example = EXAMPLES
            .iter()
            .find(|example| example.name == api.name)
            .unwrap();

          let mut violations = BTreeMap::<String, String>::new();

          for text in Sampler::new(language, seed, 8)
            .samples(count)
            .into_iter()
            .chain(example.samples())
          {
            for (violation, kind) in check(api, &text) {
              if KNOWN.iter().any(|known| {
                (known.0, known.1, known.2)
                  == (example.name, language.name(kind), violation)
              }) {
                continue;
              }

              let key = format!(
                "{} {} {violation:?}",
                example.name,
                language.name(kind),
              );

              if violations.contains_key(&key) {
                continue;
              }

              let reduced = Reducer::new(language).reduce(&text, |text| {
                check(api, text).contains(&(violation, kind))
              });

              violations.insert(key, reduced);
            }
          }

          violations
            .into_iter()
            .map(|(key, reduced)| format!("{key}: {reduced:?}"))
            .collect::<Vec<String>>()
        })
      })
      .collect::<Vec<thread::ScopedJoinHandle<Vec<String>>>>()
      .into_iter()
      .flat_map(|handle| handle.join().unwrap())
      .collect::<Vec<String>>()
  });

  assert_eq!(violations, Vec::<String>::new(), "seed {seed}");
}
