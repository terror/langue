use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Marker<'a> {
  pub(crate) carets: usize,
  pub(crate) column: usize,
  pub(crate) label: Option<&'a str>,
  pub(crate) occurrence: Occurrence,
}

impl<'a> Marker<'a> {
  pub(crate) fn parse(comment: &'a str, column: usize) -> Option<Self> {
    let rest = comment.trim_start_matches(|character: char| {
      !character.is_alphanumeric()
        && !character.is_whitespace()
        && character != '^'
    });

    let rest = rest.trim_start();

    let column = column + comment[..comment.len() - rest.len()].chars().count();

    let words = rest.trim_start_matches('^');

    let carets = rest.len() - words.len();

    if carets == 0 || !words.starts_with(char::is_whitespace) {
      return None;
    }

    let (occurrence, label) =
      match words.split_whitespace().collect::<Vec<&str>>().as_slice() {
        ["def"] => (Occurrence::Definition, None),
        ["def", label] => (Occurrence::Definition, Some(*label)),
        ["ref"] => (Occurrence::Reference, None),
        ["ref", label] => (Occurrence::Reference, Some(*label)),
        _ => return None,
      };

    Some(Self {
      carets,
      column,
      label,
      occurrence,
    })
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn parse() {
    #[track_caller]
    fn case(comment: &str, expected: Option<Marker>) {
      assert_eq!(Marker::parse(comment, 1), expected);
    }

    case(
      "#   ^^ def",
      Some(Marker {
        carets: 2,
        column: 5,
        label: None,
        occurrence: Occurrence::Definition,
      }),
    );
    case(
      "//^ ref foo",
      Some(Marker {
        carets: 1,
        column: 3,
        label: Some("foo"),
        occurrence: Occurrence::Reference,
      }),
    );
    case("# ^ foo", None);
    case("# ^def", None);
    case("# def", None);
    case("# ^ def foo bar", None);
  }
}
