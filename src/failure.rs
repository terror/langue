use super::*;

#[derive(Clone, Debug, Eq, IntoStaticStr, PartialEq)]
#[strum(serialize_all = "snake_case")]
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

impl Failure {
  #[must_use]
  pub fn comparison(&self) -> Option<(&str, &str)> {
    match self {
      Self::Diagnostics { actual, expected }
      | Self::Format { actual, expected }
      | Self::Idempotence { actual, expected }
      | Self::Lossless { actual, expected }
      | Self::Tokens { actual, expected }
      | Self::Tree { actual, expected } => Some((expected, actual)),
      Self::Grammar { .. }
      | Self::Marker { .. }
      | Self::Unformattable { .. } => None,
    }
  }

  #[must_use]
  pub fn kind(&self) -> &'static str {
    self.into()
  }

  #[must_use]
  pub fn summary(&self) -> &str {
    match self {
      Self::Diagnostics { .. } => "diagnostics do not match",
      Self::Format { .. } => "format output does not match",
      Self::Grammar { message } | Self::Marker { message } => message,
      Self::Idempotence { .. } => "formatting is not idempotent",
      Self::Lossless { .. } => "syntax tree text does not match source",
      Self::Tokens { .. } => "formatting changes tokens",
      Self::Tree { .. } => "syntax tree does not match",
      Self::Unformattable { .. } => "formatting failed",
    }
  }
}

impl Display for Failure {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    let summary = self.summary();

    if let Self::Unformattable { diagnostics } = self {
      return write!(f, "{summary}\n{diagnostics}");
    }

    let Some((expected, actual)) = self.comparison() else {
      return write!(f, "{summary}");
    };

    write!(
      f,
      "{summary}\n{}",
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

  #[test]
  fn kind() {
    assert_eq!(
      Failure::Unformattable {
        diagnostics: String::new(),
      }
      .kind(),
      "unformattable",
    );
  }
}
