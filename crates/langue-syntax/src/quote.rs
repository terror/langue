#[must_use]
pub fn quote(text: &str, delimiter: char) -> String {
  let mut string = String::from(delimiter);

  for character in text.chars() {
    match character {
      '\n' => string.push_str("\\n"),
      '\r' => string.push_str("\\r"),
      '\t' => string.push_str("\\t"),
      '\\' => string.push_str("\\\\"),
      _ if character == delimiter => {
        string.push('\\');
        string.push(character);
      }
      _ => string.push(character),
    }
  }

  string.push(delimiter);

  string
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn quoting() {
    #[track_caller]
    fn case(text: &str, delimiter: char, expected: &str) {
      assert_eq!(quote(text, delimiter), expected);
    }

    case("foo", '"', r#""foo""#);
    case(r#"foo"bar"#, '"', r#""foo\"bar""#);
    case("foo'bar", '"', r#""foo'bar""#);
    case("foo'bar", '\'', r"'foo\'bar'");
    case(r"foo\bar", '"', r#""foo\\bar""#);
    case("foo\n\r\tbar", '"', r#""foo\n\r\tbar""#);
  }
}
