use {
  langue::{Diagnostic, Language},
  pretty_assertions::assert_eq,
  std::fs,
};

#[test]
fn examples() {
  #[track_caller]
  fn case(grammar: &str, sample: &str) {
    let language = fs::read_to_string(grammar)
      .unwrap()
      .parse::<Language>()
      .unwrap();

    let text = fs::read_to_string(sample).unwrap();

    let parse = language.parse(&text);

    assert_eq!(parse.errors, Vec::<Diagnostic>::new());
    assert_eq!(parse.green.to_string(), text);

    assert_eq!(language.format(&text).unwrap(), text);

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

  case("examples/graphql.langue", "examples/graphql.graphql");
  case("examples/json.langue", "examples/json.json");
  case("examples/just.langue", "examples/just.just");
  case("examples/langue.langue", "examples/langue.langue");
  case("examples/langue.langue", "examples/lua.langue");
  case("examples/lua.langue", "examples/lua.lua");
}
