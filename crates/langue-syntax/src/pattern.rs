use super::*;

#[derive(Debug)]
pub enum Pattern {
  Literal(String),
  Regex(TokenRegex),
}

impl Pattern {
  pub(crate) fn keyword(&self) -> Option<&str> {
    match self {
      Self::Literal(text) if Self::word(text) => Some(text),
      Self::Literal(_) | Self::Regex(_) => None,
    }
  }

  #[must_use]
  pub fn match_length(&self, text: &str) -> Option<usize> {
    match self {
      Self::Literal(literal) => {
        text.starts_with(literal).then_some(literal.len())
      }
      Self::Regex(regex) => regex.match_length(text),
    }
  }

  #[must_use]
  pub fn regex_keyword(&self) -> Option<(&str, bool)> {
    let Self::Regex(regex) = self else {
      return None;
    };

    let pattern = regex.as_str();

    let (keyword, insensitive) = match pattern.strip_prefix("(?i)") {
      Some(keyword) => (keyword, true),
      None => (pattern, false),
    };

    Self::word(keyword).then_some((keyword, insensitive))
  }

  #[must_use]
  pub fn word(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|c| c.is_alphanumeric() || c == '_')
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn keyword() {
    #[track_caller]
    fn case(pattern: &Pattern, expected: Option<&str>) {
      assert_eq!(pattern.keyword(), expected);
    }

    case(&Pattern::Literal("foo".into()), Some("foo"));
    case(&Pattern::Literal("_foo".into()), Some("_foo"));
    case(&Pattern::Literal("foo-bar".into()), None);
    case(&Pattern::Literal(String::new()), None);
    case(&Pattern::Regex(TokenRegex::new("foo").unwrap()), None);
  }

  #[test]
  fn regex_keyword() {
    #[track_caller]
    fn case(pattern: &Pattern, expected: Option<(&str, bool)>) {
      assert_eq!(pattern.regex_keyword(), expected);
    }

    case(
      &Pattern::Regex(TokenRegex::new("foo").unwrap()),
      Some(("foo", false)),
    );
    case(
      &Pattern::Regex(TokenRegex::new("(?i)foo").unwrap()),
      Some(("foo", true)),
    );
    case(&Pattern::Regex(TokenRegex::new("fo+").unwrap()), None);
    case(&Pattern::Literal("foo".into()), None);
  }
}
