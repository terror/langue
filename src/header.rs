use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Header<'a> {
  Case(&'a str),
  Section(Section),
}

impl<'a> Header<'a> {
  pub(crate) fn parse(line: &'a str) -> Option<Self> {
    if line == "===" {
      return Some(Self::Case(""));
    }

    if let Some(name) = line.strip_prefix("=== ") {
      return Some(Self::Case(name.trim()));
    }

    line
      .strip_prefix("--- ")?
      .trim()
      .parse::<Section>()
      .ok()
      .map(Self::Section)
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn parse() {
    #[track_caller]
    fn case(line: &str, expected: Option<Header>) {
      assert_eq!(Header::parse(line), expected);
    }

    case("===", Some(Header::Case("")));
    case("=== foo bar ", Some(Header::Case("foo bar")));
    case("--- tree", Some(Header::Section(Section::Tree)));
    case("--- foo", None);
    case("====", None);
    case("foo", None);
  }
}
