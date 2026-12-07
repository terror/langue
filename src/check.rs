use super::*;

#[must_use]
pub fn check(source: &str) -> Vec<Diagnostic> {
  Lexer::new(source).filter_map(Token::diagnostic).collect()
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

    case("foo", &[]);
    case("$", &[("unexpected character `$`", 0..1)]);
    case("'foo", &[("unterminated literal", 0..4)]);
    case("/foo", &[("unterminated regex", 0..4)]);
  }
}
