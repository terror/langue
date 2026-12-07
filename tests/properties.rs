use {
  hegel::{TestCase, generators},
  langue::{Diagnostic, Edit, Language},
  std::{fs, iter, sync::LazyLock},
};

const EXAMPLES: [(&str, &str); 5] = [
  ("examples/graphql.langue", "examples/graphql.graphql"),
  ("examples/json.langue", "examples/json.json"),
  ("examples/just.langue", "examples/just.just"),
  ("examples/langue.langue", "examples/lua.langue"),
  ("examples/lua.langue", "examples/lua.lua"),
];

static GENERATORS: LazyLock<Vec<(usize, generators::LarkGenerator)>> =
  LazyLock::new(|| {
    LANGUAGES
      .iter()
      .enumerate()
      .filter_map(|(index, (grammar, _, _))| {
        let generator = generators::from_lark(
          &langue::Backend::Lark
            .generate(grammar)
            .ok()?
            .pop()?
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

        Some((index, generator))
      })
      .collect()
  });

static LANGUAGES: LazyLock<Vec<(String, Language, String)>> =
  LazyLock::new(|| {
    EXAMPLES
      .iter()
      .map(|(grammar, sample)| {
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

#[hegel::test]
fn checking_reports_valid_ranges(tc: TestCase) {
  let (grammar, _, _) = example(&tc);

  let text = mutate(&tc, grammar);

  assert_ranges(&text, &langue::check(&text));
}

#[hegel::test]
fn formatting_is_idempotent(tc: TestCase) {
  let (_, language, sample) = example(&tc);

  let text = mutate(&tc, sample);

  if let Ok(formatted) = language.format(&text) {
    assert_eq!(language.format(&formatted), Ok(formatted));
  }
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
