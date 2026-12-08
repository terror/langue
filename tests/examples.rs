use {super::*, pretty_assertions::assert_eq};

#[test]
fn examples() {
  for example in EXAMPLES {
    let language = example.language();

    for text in example.samples() {
      let analysis = Analysis::new(language, &text);

      assert_eq!(analysis.diagnostics, Vec::<Diagnostic>::new());
      assert_eq!(analysis.parse.green.to_string(), text);

      assert_eq!(langue::format(language, &text).unwrap(), text);

      for (end, _) in text.char_indices() {
        let prefix = &text[..end];
        assert_eq!(language.parse(prefix).green.to_string(), prefix);
      }

      for lexeme in language.lex(&text) {
        let deleted = format!(
          "{}{}",
          &text[..lexeme.range.start],
          &text[lexeme.range.end..]
        );

        assert_eq!(language.parse(&deleted).green.to_string(), deleted);
      }
    }
  }
}

#[test]
fn fixtures() {
  for example in EXAMPLES {
    for case in example.fixture().cases {
      assert_eq!(
        case.run(example.language()),
        Vec::<Failure>::new(),
        "{}",
        case.name,
      );
    }
  }
}
