use super::*;

static GENERATORS: LazyLock<Vec<(&Example, generators::LarkGenerator)>> =
  LazyLock::new(|| {
    EXAMPLES
      .iter()
      .filter(|example| example.lark)
      .map(|example| {
        let generator = generators::from_lark(
          &langue::Backend::Lark
            .generate(example.grammar(), None)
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

        (example, generator)
      })
      .collect()
  });

static SAMPLES: LazyLock<Vec<(&Example, String)>> = LazyLock::new(|| {
  EXAMPLES
    .iter()
    .flat_map(|example| example.samples().map(move |sample| (example, sample)))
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

fn example(tc: &TestCase) -> &'static (&'static Example, String) {
  &SAMPLES[index(tc, 0, SAMPLES.len() - 1)]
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
  let (example, _) = example(&tc);

  let text = mutate(&tc, example.grammar());

  assert_ranges(&text, &langue::check(&text));
}

#[hegel::test]
fn formatting_is_idempotent(tc: TestCase) {
  let (example, sample) = example(&tc);

  let language = example.language();

  let sample = if tc.draw(generators::booleans()) {
    sample.replace('\n', "\r\n")
  } else {
    sample.clone()
  };

  let text = mutate(&tc, &sample);

  if let Ok(formatted) = langue::format(language, &text) {
    assert_eq!(langue::format(language, &formatted), Ok(formatted));
  }
}

#[hegel::test]
fn formatting_preserves_trees(tc: TestCase) {
  let (example, sample) = example(&tc);

  let language = example.language();

  let comment = format!("{}\n", example.comment);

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

  let formatted = langue::format(language, &text).unwrap();

  assert_eq!(
    tree(language, &language.parse(&formatted).syntax()),
    tree(language, &parse.syntax()),
  );
}

#[hegel::test]
fn generated_programs_parse(tc: TestCase) {
  let (example, generator) = &GENERATORS[index(&tc, 0, GENERATORS.len() - 1)];

  let text = tc.draw(generator);

  assert_eq!(
    example.language().parse(&text).errors,
    Vec::<Diagnostic>::new()
  );
}

#[hegel::test]
fn parsing_is_lossless(tc: TestCase) {
  let (example, sample) = example(&tc);

  let language = example.language();

  let text = mutate(&tc, sample);

  let parse = language.parse(&text);

  assert_eq!(parse.green.to_string(), text);

  assert_ranges(&text, &parse.errors);
}

#[hegel::test]
fn decoding_agrees_with_viability(tc: TestCase) {
  let (example, sample) = example(&tc);

  let text = mutate(&tc, sample);

  let vocabulary = Vocabulary::new::<&str>([]);

  let Some(mut decoder) = Decoder::new(example.language(), &vocabulary) else {
    return;
  };

  assert_eq!(
    decoder.push(text.as_bytes()),
    Viability::new(example.language()).viable(&text),
    "{text:?}",
  );
}

#[hegel::test]
fn masks_agree_with_pushes(tc: TestCase) {
  let (example, sample) = example(&tc);

  let sample = sample.as_bytes();

  let prefix = &sample[..index(&tc, 0, sample.len())];

  let tokens = (0..16)
    .map(|_| {
      let start = index(&tc, 0, sample.len() - 1);
      &sample[start..index(&tc, start + 1, sample.len().min(start + 8))]
    })
    .collect::<Vec<&[u8]>>();

  let vocabulary = Vocabulary::new(&tokens);

  let Some(mut decoder) = Decoder::new(example.language(), &vocabulary) else {
    return;
  };

  assert!(decoder.push(prefix));

  for (token, allowed) in tokens.iter().zip(decoder.mask()) {
    let mut decoder = Decoder::new(example.language(), &vocabulary).unwrap();

    assert!(decoder.push(prefix));

    assert_eq!(decoder.push(token), allowed, "{prefix:?} {token:?}");
  }
}

#[hegel::test]
fn merging_one_change_applies_it(tc: TestCase) {
  let (example, sample) = example(&tc);

  let language = example.language();

  let text = mutate(&tc, sample);

  let merger = Merger::new(language);

  assert_eq!(
    merger.merge(sample, &text, sample),
    Merge {
      conflicts: 0,
      text: text.clone(),
    },
  );

  let merge = merger.merge(sample, sample, &text);

  assert_eq!(merge.conflicts, 0);

  assert_eq!(
    Differ::new(language).diff(
      &language.parse(&text).syntax(),
      &language.parse(&merge.text).syntax(),
    ),
    Vec::new(),
    "{text:?} {:?}",
    merge.text,
  );
}

#[hegel::test]
fn samples_decode(tc: TestCase) {
  let (example, sample) = example(&tc);

  let (head, tail) = sample.as_bytes().split_at(index(&tc, 0, sample.len()));

  let vocabulary = Vocabulary::new::<&str>([]);

  let Some(mut decoder) = Decoder::new(example.language(), &vocabulary) else {
    return;
  };

  assert!(decoder.push(head), "{head:?}");

  assert!(decoder.push(tail), "{tail:?}");

  assert!(decoder.complete());
}

#[hegel::test]
fn prefixes_are_viable(tc: TestCase) {
  let (example, sample) = example(&tc);

  let boundaries = sample
    .char_indices()
    .map(|(i, _)| i)
    .chain([sample.len()])
    .collect::<Vec<usize>>();

  let prefix = &sample[..boundaries[index(&tc, 0, boundaries.len() - 1)]];

  assert!(
    Viability::new(example.language()).viable(prefix),
    "{prefix:?}",
  );
}

#[hegel::test]
fn sampled_programs_parse(tc: TestCase) {
  let examples = EXAMPLES
    .iter()
    .filter(|example| example.lark)
    .collect::<Vec<&Example>>();

  let language = examples[index(&tc, 0, examples.len() - 1)].language();

  let sample =
    Sampler::new(language, tc.draw(generators::integers::<u64>()), 8)
      .sample()
      .unwrap();

  assert_eq!(language.parse(&sample).errors, Vec::<Diagnostic>::new());
}

#[hegel::test]
fn reparsing_matches_parsing(tc: TestCase) {
  let (example, sample) = example(&tc);

  let language = example.language();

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
