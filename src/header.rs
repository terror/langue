use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Header<'a> {
  Case(&'a str),
  Section(Section),
  Unknown(&'a str),
}

impl<'a> Header<'a> {
  pub(crate) fn parse(line: &'a str) -> Option<Self> {
    if line == "===" {
      return Some(Self::Case(""));
    }

    if let Some(name) = line.strip_prefix("=== ") {
      return Some(Self::Case(name.trim()));
    }

    let name = line.strip_prefix("--- ")?.trim();

    if name.is_empty() || name.contains(char::is_whitespace) {
      return None;
    }

    Some(
      name
        .parse::<Section>()
        .map_or(Self::Unknown(name), Self::Section),
    )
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
    case("--- foo", Some(Header::Unknown("foo")));
    case("--- foo bar", None);
    case("====", None);
    case("foo", None);
  }
}
