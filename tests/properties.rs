use {
  hegel::{TestCase, generators},
  langue::{Diagnostic, Edit, Language, Sampler, SyntaxNode},
  rowan::NodeOrToken,
  std::{fs, iter, sync::LazyLock},
};

const EXAMPLES: [(&str, &str, &str); 9] = [
  (
    "examples/graphql.langue",
    "examples/graphql.graphql",
    "# foo",
  ),
  ("examples/ini.langue", "examples/ini.ini", "; foo"),
  ("examples/json.langue", "examples/json.json", ""),
  ("examples/just.langue", "examples/just.just", "# foo"),
  ("examples/langue.langue", "examples/lua.langue", "// foo"),
  ("examples/lua.langue", "examples/lua.lua", "-- foo"),
  ("examples/modules.langue", "examples/modules.mod", "# foo"),
  ("examples/sql.langue", "examples/sql.sql", "-- foo"),
  ("examples/toml.langue", "examples/toml.toml", "# foo"),
];

const GENERATED: [&str; 2] =
  ["examples/graphql.langue", "examples/json.langue"];

static GENERATORS: LazyLock<Vec<(usize, generators::LarkGenerator)>> =
  LazyLock::new(|| {
    EXAMPLES
      .iter()
      .enumerate()
      .filter(|(_, (grammar, _, _))| GENERATED.contains(grammar))
      .map(|(index, _)| {
        let generator = generators::from_lark(
          &langue::Backend::Lark
            .generate(&LANGUAGES[index].0)
            .unwrap()
            .pop()
            .unwrap()
            .contents,
        )
        .alphabet(
          generators::characters()
            .min_codepoint(0x20)
            .max_codepoint(0x7e)
            .include_characters("\t\n"),
        )
        .max_size(200)
        .max_depth(8);

        (index, generator)
      })
      .collect()
  });

static LANGUAGES: LazyLock<Vec<(String, Language, String)>> =
  LazyLock::new(|| {
    EXAMPLES
      .iter()
      .map(|(grammar, sample, _)| {
        let grammar = fs::read_to_string(grammar).unwrap();
        let language = grammar.parse::<Language>().unwrap();
        (grammar, language, fs::read_to_string(sample).unwrap())
      })
      .collect()
  });

#[track_caller]
fn assert_ranges(text: &str, diagnostics: &[Diagnostic]) {
  for diagnostic in diagnostics {
    for range in iter::once(&diagnostic.range)
      .chain(diagnostic.labels.iter().map(|label| &label.range))
    {
      assert!(range.start <= range.end, "{range:?}");
      assert!(text.get(range.clone()).is_some(), "{range:?}");
    }
  }
}

fn edit(tc: &TestCase, text: &str) -> Edit {
  let boundaries = text
    .char_indices()
    .map(|(i, _)| i)
    .chain([text.len()])
    .collect::<Vec<usize>>();

  let start = index(tc, 0, boundaries.len() - 1);

  let end = index(tc, start, boundaries.len() - 1);

  Edit {
    range: boundaries[start]..boundaries[end],
    text: tc.draw(generators::text().max_size(8)),
  }
}

fn example(tc: &TestCase) -> &'static (String, Language, String) {
  &LANGUAGES[tc.draw(
    generators::integers::<usize>()
      .min_value(0)
      .max_value(LANGUAGES.len() - 1),
  )]
}

fn index(tc: &TestCase, min: usize, max: usize) -> usize {
  tc.draw(
    generators::integers::<usize>()
      .min_value(min)
      .max_value(max),
  )
}

fn mutate(tc: &TestCase, text: &str) -> String {
  let mut text = text.to_owned();

  for _ in 0..index(tc, 0, 4) {
    edit(tc, &text).apply(&mut text);
  }

  text
}

fn tree(language: &Language, node: &SyntaxNode) -> String {
  let children = node
    .children_with_tokens()
    .filter_map(|element| match element {
      NodeOrToken::Node(node) => Some(tree(language, &node)),
      NodeOrToken::Token(token)
        if language.trivia(token.kind()) && token.text().trim().is_empty() =>
      {
        None
      }
      NodeOrToken::Token(token) => Some(format!(
        "{}={:?}",
        language.name(token.kind()),
        token.text()
      )),
    })
    .collect::<Vec<String>>();

  format!("({} {})", language.name(node.kind()), children.join(" "))
}

#[hegel::test]
fn checking_reports_valid_ranges(tc: TestCase) {
  let (grammar, _, _) = example(&tc);

  let text = mutate(&tc, grammar);

  assert_ranges(&text, &langue::check(&text));
}

#[hegel::test]
fn formatting_is_idempotent(tc: TestCase) {
  let (_, language, sample) = example(&tc);

  let sample = if tc.draw(generators::booleans()) {
    sample.replace('\n', "\r\n")
  } else {
    sample.clone()
  };

  let text = mutate(&tc, &sample);

  if let Ok(formatted) = language.format(&text) {
    assert_eq!(language.format(&formatted), Ok(formatted));
  }
}

#[hegel::test]
fn formatting_preserves_trees(tc: TestCase) {
  let i = index(&tc, 0, EXAMPLES.len() - 1);

  let (_, language, sample) = &LANGUAGES[i];

  let comment = format!("{}\n", EXAMPLES[i].2);

  let lexemes = language
    .lex(sample)
    .into_iter()
    .map(|lexeme| &sample[lexeme.range])
    .collect::<Vec<&str>>();

  let mut pieces = lexemes.clone();

  for _ in 0..=index(&tc, 0, 3) {
    let position = index(&tc, 0, pieces.len());

    let piece = lexemes[index(&tc, 0, lexemes.len() - 1)];

    match index(&tc, 0, 3) {
      0 => pieces.insert(position, piece),
      1 => pieces.insert(position, &comment),
      2 if position < pieces.len() => {
        pieces.remove(position);
      }
      _ if position < pieces.len() => pieces[position] = piece,
      _ => {}
    }
  }

  let text = pieces.concat();

  let parse = language.parse(&text);

  if !parse.errors.is_empty() {
    return;
  }

  let formatted = language.format(&text).unwrap();

  assert_eq!(
    tree(language, &language.parse(&formatted).syntax()),
    tree(language, &parse.syntax()),
  );
}

#[hegel::test]
fn generated_programs_parse(tc: TestCase) {
  let (index, generator) = &GENERATORS[index(&tc, 0, GENERATORS.len() - 1)];

  let text = tc.draw(generator);

  assert_eq!(
    LANGUAGES[*index].1.parse(&text).errors,
    Vec::<Diagnostic>::new()
  );
}

#[hegel::test]
fn parsing_is_lossless(tc: TestCase) {
  let (_, language, sample) = example(&tc);

  let text = mutate(&tc, sample);

  let parse = language.parse(&text);

  assert_eq!(parse.green.to_string(), text);

  assert_ranges(&text, &parse.errors);
}

#[hegel::test]
fn sampled_programs_parse(tc: TestCase) {
  let grammar = GENERATED[index(&tc, 0, GENERATED.len() - 1)];

  let (_, language, _) = &LANGUAGES[EXAMPLES
    .iter()
    .position(|(path, _, _)| *path == grammar)
    .unwrap()];

  let sample =
    Sampler::new(language, tc.draw(generators::integers::<u64>()), 8)
      .sample()
      .unwrap();

  assert_eq!(language.parse(&sample).errors, Vec::<Diagnostic>::new());
}

#[hegel::test]
fn reparsing_matches_parsing(tc: TestCase) {
  let (_, language, sample) = example(&tc);

  let text = mutate(&tc, sample);

  let parse = language.parse(&text);

  let edit = edit(&tc, &text);

  let mut text = text;

  edit.apply(&mut text);

  assert_eq!(
    language.reparse(&parse, &edit, &text),
    language.parse(&text)
  );
}
