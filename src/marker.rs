use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Marker<'a> {
  pub(crate) carets: usize,
  pub(crate) column: usize,
  pub(crate) label: Option<&'a str>,
  pub(crate) occurrence: Occurrence,
}

impl<'a> Marker<'a> {
  pub(crate) fn parse(
    comment: &'a str,
    line: usize,
    column: usize,
  ) -> Option<Result<Self, String>> {
    let rest = comment.trim_start_matches(|character: char| {
      !character.is_alphanumeric()
        && !character.is_whitespace()
        && character != '^'
    });

    let rest = rest.trim_start();

    let column = column + comment[..comment.len() - rest.len()].chars().count();

    let words = rest.trim_start_matches('^');

    let carets = rest.len() - words.len();

    if carets == 0 {
      return None;
    }

    let malformed = |message: String| {
      Some(Err(format!(
        "malformed marker at {}:{}: {message}",
        line + 1,
        column + 1,
      )))
    };

    let (occurrence, label) =
      match words.split_whitespace().collect::<Vec<&str>>().as_slice() {
        [] => return malformed("expected `def` or `ref` after carets".into()),
        ["def"] => (Occurrence::Definition, None),
        ["def", label] => (Occurrence::Definition, Some(*label)),
        ["ref"] => (Occurrence::Reference, None),
        ["ref", label] => (Occurrence::Reference, Some(*label)),
        ["def" | "ref", _, extra, ..] => {
          return malformed(format!("unexpected `{extra}` after label"));
        }
        [word, ..] => {
          return malformed(format!("expected `def` or `ref`, found `{word}`"));
        }
      };

    Some(Ok(Self {
      carets,
      column,
      label,
      occurrence,
    }))
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn parse() {
    #[track_caller]
    fn case(comment: &str, expected: Option<Result<Marker, &str>>) {
      assert_eq!(
        Marker::parse(comment, 1, 1),
        expected.map(|result| result.map_err(str::to_owned)),
      );
    }

    case(
      "#   ^^ def",
      Some(Ok(Marker {
        carets: 2,
        column: 5,
        label: None,
        occurrence: Occurrence::Definition,
      })),
    );
    case(
      "//^ref foo",
      Some(Ok(Marker {
        carets: 1,
        column: 3,
        label: Some("foo"),
        occurrence: Occurrence::Reference,
      })),
    );
    case("# def", None);
    case("# x^2", None);
    case(
      "# ^",
      Some(Err(
        "malformed marker at 2:4: expected `def` or `ref` after carets",
      )),
    );
    case(
      "# ^ deff",
      Some(Err(
        "malformed marker at 2:4: expected `def` or `ref`, found `deff`",
      )),
    );
    case(
      "# ^ def foo bar",
      Some(Err("malformed marker at 2:4: unexpected `bar` after label")),
    );
  }
}
