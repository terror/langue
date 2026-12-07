use super::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Diagnostic {
  pub labels: Vec<Label>,
  pub message: String,
  pub range: Range<usize>,
  pub severity: Severity,
}

impl Diagnostic {
  pub(crate) fn label(
    mut self,
    message: impl Into<String>,
    range: Range<usize>,
  ) -> Self {
    self.labels.push(Label {
      message: message.into(),
      range,
    });

    self
  }

  pub(crate) fn new(message: impl Into<String>, range: Range<usize>) -> Self {
    Self {
      labels: Vec::new(),
      message: message.into(),
      range,
      severity: Severity::Error,
    }
  }
}
