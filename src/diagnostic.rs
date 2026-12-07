use super::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Diagnostic {
  pub labels: Vec<Label>,
  pub message: String,
  pub range: Range<usize>,
  pub severity: Severity,
}

impl Diagnostic {
  #[must_use]
  pub fn is_error(&self) -> bool {
    self.severity == Severity::Error
  }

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

  #[cfg(feature = "server")]
  pub(crate) fn lsp(
    self,
    rope: &Rope,
    uri: &lsp_types::Url,
  ) -> lsp_types::Diagnostic {
    lsp_types::Diagnostic {
      message: self.message,
      range: rope.lsp_range(self.range),
      related_information: (!self.labels.is_empty()).then(|| {
        self
          .labels
          .into_iter()
          .map(|label| lsp_types::DiagnosticRelatedInformation {
            location: lsp_types::Location::new(
              uri.clone(),
              rope.lsp_range(label.range),
            ),
            message: label.message,
          })
          .collect()
      }),
      severity: Some(self.severity.into()),
      source: Some(env!("CARGO_PKG_NAME").into()),
      ..lsp_types::Diagnostic::default()
    }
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
