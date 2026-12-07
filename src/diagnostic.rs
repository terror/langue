use super::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Diagnostic {
  pub message: String,
  pub range: Range<usize>,
  pub severity: Severity,
}

impl Diagnostic {
  pub(crate) fn error(message: impl Into<String>, range: Range<usize>) -> Self {
    Self {
      message: message.into(),
      range,
      severity: Severity::Error,
    }
  }

  pub(crate) fn warning(
    message: impl Into<String>,
    range: Range<usize>,
  ) -> Self {
    Self {
      message: message.into(),
      range,
      severity: Severity::Warning,
    }
  }
}
