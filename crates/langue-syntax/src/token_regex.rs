use super::*;

#[derive(Clone, Debug)]
pub struct TokenRegex {
  pattern: String,
  regex: meta::Regex,
}

impl TokenRegex {
  pub const FIRST_MATCH_SHORTER: &'static str =
    "regexes whose first match is shorter than their longest match";

  #[must_use]
  pub fn as_str(&self) -> &str {
    &self.pattern
  }

  #[must_use]
  pub fn captures_len(&self) -> usize {
    self.regex.captures_len()
  }

  #[must_use]
  pub fn first_match_shorter(pattern: &str) -> bool {
    let build = |kind: MatchKind| {
      dense::Builder::new()
        .configure(
          dense::Config::new()
            .dfa_size_limit(Some(1 << 20))
            .match_kind(kind)
            .start_kind(StartKind::Anchored),
        )
        .build(pattern)
        .ok()
    };

    let (Some(first), Some(longest)) =
      (build(MatchKind::LeftmostFirst), build(MatchKind::All))
    else {
      return false;
    };

    let start = start::Config::new().anchored(Anchored::Yes);

    let (Ok(first_start), Ok(longest_start)) =
      (first.start_state(&start), longest.start_state(&start))
    else {
      return false;
    };

    let mut pending = vec![(first_start, longest_start)];

    let mut seen = HashSet::new();

    while let Some((first_state, longest_state)) = pending.pop() {
      if !seen.insert((first_state, longest_state)) {
        continue;
      }

      let end = (
        first.next_eoi_state(first_state),
        longest.next_eoi_state(longest_state),
      );

      for (first_state, longest_state) in [(first_state, longest_state), end] {
        if longest.is_match_state(longest_state)
          && !first.is_match_state(first_state)
        {
          return true;
        }
      }

      for byte in u8::MIN..=u8::MAX {
        let next = (
          first.next_state(first_state, byte),
          longest.next_state(longest_state, byte),
        );

        if !longest.is_dead_state(next.1) {
          pending.push(next);
        }
      }
    }

    false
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
  fn first_match_shorter() {
    #[track_caller]
    fn case(pattern: &str, expected: bool) {
      assert_eq!(TokenRegex::first_match_shorter(pattern), expected);
    }

    case("foo|foobar", true);
    case("foobar|foo", false);
    case("foo(bar)?", false);
    case("foo(bar)??", true);
    case("[a-z]+", false);
  }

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
