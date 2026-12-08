use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Assertion<'a> {
  Completion(Option<&'a str>),
  Definition(Option<&'a str>),
  Diagnostic {
    code: Option<&'a str>,
    message: Option<&'a str>,
    severity: Severity,
  },
  Goto(&'a str),
  Help(&'a str),
  Highlight(&'a str),
  Hover(&'a str),
  Label(&'a str),
  Reference(Option<&'a str>),
  Unresolved,
}

impl<'a> Assertion<'a> {
  fn diagnostic(severity: Severity, rest: &'a str) -> Result<Self, String> {
    let (code, rest) = match rest.strip_prefix('[') {
      Some(rest) => {
        let Some((code, rest)) = rest.split_once(']') else {
          return Err("expected `]` after code".into());
        };

        (Some(code.trim()), rest)
      }
      None => (None, rest),
    };

    let message = if rest.trim().is_empty() {
      None
    } else {
      Some(Self::message(&severity.to_string(), rest)?)
    };

    Ok(Self::Diagnostic {
      code,
      message,
      severity,
    })
  }

  fn goto(rest: &'a str) -> Result<Self, String> {
    match Self::name(rest, Self::Reference)? {
      Self::Reference(Some(label)) => Ok(Self::Goto(label)),
      _ => Err("expected a label after `definition`".into()),
    }
  }

  fn message(word: &str, rest: &'a str) -> Result<&'a str, String> {
    let message = rest
      .strip_prefix(':')
      .map(str::trim)
      .filter(|message| !message.is_empty());

    message.ok_or_else(|| format!("expected `:` and a message after `{word}`"))
  }

  fn name(
    rest: &'a str,
    name: fn(Option<&'a str>) -> Self,
  ) -> Result<Self, String> {
    match rest.split_whitespace().collect::<Vec<&str>>().as_slice() {
      [] => Ok(name(None)),
      [label] => Ok(name(Some(label))),
      [_, extra, ..] => Err(format!("unexpected `{extra}` after label")),
    }
  }

  fn parse(text: &'a str) -> Result<Self, String> {
    let (word, rest) = text
      .find([' ', '\t', '[', ':'])
      .map_or((text, ""), |end| text.split_at(end));

    match word {
      "" => Err("expected an assertion after carets".into()),
      "completion" if rest.trim().is_empty() => Ok(Self::Completion(None)),
      "completion" => Ok(Self::Completion(Some(Self::message(word, rest)?))),
      "def" => Self::name(rest, Self::Definition),
      "definition" => Self::goto(rest),
      "error" => Self::diagnostic(Severity::Error, rest),
      "help" => Ok(Self::Help(Self::message(word, rest)?)),
      "highlight" => Ok(Self::Highlight(Self::message(word, rest)?)),
      "hover" => Ok(Self::Hover(Self::message(word, rest)?)),
      "label" => Ok(Self::Label(Self::message(word, rest)?)),
      "ref" => Self::name(rest, Self::Reference),
      "unresolved" => match rest.split_whitespace().next() {
        Some(extra) => Err(format!("unexpected `{extra}` after `unresolved`")),
        None => Ok(Self::Unresolved),
      },
      "warning" => Self::diagnostic(Severity::Warning, rest),
      _ => Err(format!(
        "expected `def`, `ref`, `error`, `warning`, `label`, `help`, `hover`, `definition`, `completion`, `highlight` or `unresolved`, found `{word}`"
      )),
    }
  }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Marker<'a> {
  pub(crate) assertion: Assertion<'a>,
  pub(crate) carets: usize,
  pub(crate) column: usize,
}

impl<'a> Marker<'a> {
  fn line_assertion(text: &str) -> bool {
    ["error", "help", "warning"].iter().any(|word| {
      text
        .strip_prefix(word)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with(['[', ':']))
    })
  }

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

    let (column, carets, text) = if let Some(text) = rest.strip_prefix("<-") {
      (column, 1, text)
    } else {
      let text = rest.trim_start_matches('^');

      (
        column + comment[..comment.len() - rest.len()].chars().count(),
        rest.len() - text.len(),
        text,
      )
    };

    if carets == 0 && !Self::line_assertion(text) {
      return None;
    }

    let malformed = |message: String| {
      Err(format!(
        "malformed marker at {}:{}: {message}",
        line + 1,
        column + 1,
      ))
    };

    let assertion = match Assertion::parse(text.trim()) {
      Ok(assertion) => assertion,
      Err(message) => return Some(malformed(message)),
    };

    if carets > 0 && matches!(assertion, Assertion::Help(_)) {
      return Some(malformed("`help` takes no carets".into()));
    }

    Some(Ok(Self {
      assertion,
      carets,
      column,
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
        assertion: Assertion::Definition(None),
        carets: 2,
        column: 5,
      })),
    );
    case(
      "//^ref foo",
      Some(Ok(Marker {
        assertion: Assertion::Reference(Some("foo")),
        carets: 1,
        column: 3,
      })),
    );
    case(
      "# ^^^ error[foo]: bar baz",
      Some(Ok(Marker {
        assertion: Assertion::Diagnostic {
          code: Some("foo"),
          message: Some("bar baz"),
          severity: Severity::Error,
        },
        carets: 3,
        column: 3,
      })),
    );
    case(
      "-- warning",
      Some(Ok(Marker {
        assertion: Assertion::Diagnostic {
          code: None,
          message: None,
          severity: Severity::Warning,
        },
        carets: 0,
        column: 4,
      })),
    );
    case(
      "# ^ label: foo",
      Some(Ok(Marker {
        assertion: Assertion::Label("foo"),
        carets: 1,
        column: 3,
      })),
    );
    case(
      "# help: foo",
      Some(Ok(Marker {
        assertion: Assertion::Help("foo"),
        carets: 0,
        column: 3,
      })),
    );
    case(
      "# <- ref foo",
      Some(Ok(Marker {
        assertion: Assertion::Reference(Some("foo")),
        carets: 1,
        column: 1,
      })),
    );
    case("# def", None);
    case("# x^2", None);
    case("# error handling", None);
    case("# label: foo", None);
    case(
      "# ^",
      Some(Err(
        "malformed marker at 2:4: expected an assertion after carets",
      )),
    );
    case(
      "# ^ deff",
      Some(Err(
        "malformed marker at 2:4: expected `def`, `ref`, `error`, `warning`, `label`, `help`, `hover`, `definition`, `completion`, `highlight` or `unresolved`, found `deff`",
      )),
    );
    case(
      "# ^ def foo bar",
      Some(Err("malformed marker at 2:4: unexpected `bar` after label")),
    );
    case(
      "# error[foo",
      Some(Err("malformed marker at 2:4: expected `]` after code")),
    );
    case(
      "# error[foo] bar",
      Some(Err(
        "malformed marker at 2:4: expected `:` and a message after `error`",
      )),
    );
    case(
      "# ^ completion",
      Some(Ok(Marker {
        assertion: Assertion::Completion(None),
        carets: 1,
        column: 3,
      })),
    );
    case(
      "# ^ completion: foo, bar",
      Some(Ok(Marker {
        assertion: Assertion::Completion(Some("foo, bar")),
        carets: 1,
        column: 3,
      })),
    );
    case(
      "# ^ definition foo",
      Some(Ok(Marker {
        assertion: Assertion::Goto("foo"),
        carets: 1,
        column: 3,
      })),
    );
    case(
      "# ^ highlight: foo",
      Some(Ok(Marker {
        assertion: Assertion::Highlight("foo"),
        carets: 1,
        column: 3,
      })),
    );
    case(
      "# ^ hover: foo bar",
      Some(Ok(Marker {
        assertion: Assertion::Hover("foo bar"),
        carets: 1,
        column: 3,
      })),
    );
    case("# hover: foo", None);
    case(
      "# ^ unresolved",
      Some(Ok(Marker {
        assertion: Assertion::Unresolved,
        carets: 1,
        column: 3,
      })),
    );
    case(
      "# ^ unresolved foo",
      Some(Err(
        "malformed marker at 2:4: unexpected `foo` after `unresolved`",
      )),
    );
    case(
      "# ^ definition",
      Some(Err(
        "malformed marker at 2:4: expected a label after `definition`",
      )),
    );
    case(
      "# ^ help: foo",
      Some(Err("malformed marker at 2:4: `help` takes no carets")),
    );
  }
}
