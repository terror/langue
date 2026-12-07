use super::*;

#[derive(Debug)]
pub(crate) enum Pattern {
  Literal(String),
  Regex(Regex),
}

impl Pattern {
  pub(crate) fn keyword(&self) -> Option<&str> {
    match self {
      Self::Literal(text) if Self::word(text) => Some(text),
      Self::Literal(_) | Self::Regex(_) => None,
    }
  }

  pub(crate) fn match_length(&self, text: &str) -> Option<usize> {
    match self {
      Self::Literal(literal) => {
        text.starts_with(literal).then_some(literal.len())
      }
      Self::Regex(regex) => regex.find(text).map(|found| found.end()),
    }
  }

  pub(crate) fn word(text: &str) -> bool {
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
    case(&Pattern::Regex(Regex::new("foo").unwrap()), None);
  }
}
