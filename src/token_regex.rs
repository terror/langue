use super::*;

#[derive(Clone, Debug)]
pub(crate) struct TokenRegex {
  pattern: String,
  regex: meta::Regex,
}

impl TokenRegex {
  pub(crate) fn as_str(&self) -> &str {
    &self.pattern
  }

  pub(crate) fn captures_len(&self) -> usize {
    self.regex.captures_len()
  }

  pub(crate) fn match_length(&self, text: &str) -> Option<usize> {
    self
      .regex
      .search_half(&Input::new(text).anchored(Anchored::Yes))
      .map(|found| found.offset())
  }

  pub(crate) fn new(pattern: &str) -> Result<Self, Box<meta::BuildError>> {
    let regex = meta::Regex::builder()
      .configure(meta::Regex::config().match_kind(MatchKind::All))
      .build(pattern)
      .map_err(Box::new)?;

    Ok(Self {
      pattern: pattern.into(),
      regex,
    })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn match_length() {
    #[track_caller]
    fn case(pattern: &str, text: &str, expected: Option<usize>) {
      assert_eq!(
        TokenRegex::new(pattern).unwrap().match_length(text),
        expected,
      );
    }

    case("=|==", "==", Some(2));
    case("foo", "barfoo", None);
  }
}
