use super::*;

#[must_use]
pub fn check(source: &str) -> Vec<Diagnostic> {
  match Lexer::lex(source) {
    Ok(tokens) => Parser::parse(&tokens)
      .into_iter()
      .map(Diagnostic::from)
      .collect(),
    Err(error) => vec![error.into()],
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn diagnostics() {
    #[track_caller]
    fn case(source: &str, expected: &[(&str, Range<usize>)]) {
      assert_eq!(
        check(source),
        expected
          .iter()
          .map(|(message, range)| Diagnostic {
            message: (*message).into(),
            range: range.clone(),
          })
          .collect::<Vec<Diagnostic>>(),
      );
    }

    case("grammar foo;", &[]);

    case("$", &[("unknown start of token '$'", 0..1)]);

    case("'foo", &[("unterminated literal", 0..1)]);

    case("/foo", &[("unterminated regex", 0..1)]);

    case(
      "",
      &[("expected keyword `grammar`, but found end of file", 0..0)],
    );

    case(
      "grammar foo; bar; token baz = qux;",
      &[
        (
          "expected keyword `token` or `trivia`, but found identifier `bar`",
          13..16,
        ),
        ("expected regex, but found identifier", 30..33),
      ],
    );
  }
}
