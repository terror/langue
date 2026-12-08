use super::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Failure {
  Diagnostics { actual: String, expected: String },
  Format { actual: String, expected: String },
  Grammar { message: String },
  Idempotence { actual: String, expected: String },
  Lossless { actual: String, expected: String },
  Marker { message: String },
  Tokens { actual: String, expected: String },
  Tree { actual: String, expected: String },
  Unformattable { diagnostics: String },
}

impl Display for Failure {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    let (message, expected, actual) = match self {
      Self::Diagnostics { actual, expected } => {
        ("diagnostics do not match", expected, actual)
      }
      Self::Format { actual, expected } => {
        ("format output does not match", expected, actual)
      }
      Self::Idempotence { actual, expected } => {
        ("formatting is not idempotent", expected, actual)
      }
      Self::Lossless { actual, expected } => {
        ("syntax tree text does not match source", expected, actual)
      }
      Self::Grammar { message } | Self::Marker { message } => {
        return write!(f, "{message}");
      }
      Self::Tokens { actual, expected } => {
        ("formatting changes tokens", expected, actual)
      }
      Self::Tree { actual, expected } => {
        ("syntax tree does not match", expected, actual)
      }
      Self::Unformattable { diagnostics } => {
        return write!(f, "formatting failed\n{diagnostics}");
      }
    };

    write!(
      f,
      "{message}\n{}",
      TextDiff::from_lines(expected, actual)
        .unified_diff()
        .header("expected", "actual"),
    )
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn display() {
    #[track_caller]
    fn case(failure: &Failure, expected: &str) {
      assert_eq!(failure.to_string(), expected);
    }

    case(
      &Failure::Tree {
        actual: "foo\n".into(),
        expected: "bar\n".into(),
      },
      "syntax tree does not match\n--- expected\n+++ actual\n@@ -1 +1 @@\n-bar\n+foo\n",
    );

    case(
      &Failure::Marker {
        message: "foo".into(),
      },
      "foo",
    );

    case(
      &Failure::Unformattable {
        diagnostics: "foo\n".into(),
      },
      "formatting failed\nfoo\n",
    );
  }
}
