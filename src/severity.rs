#[cfg(feature = "server")]
use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Severity {
  Error,
  Warning,
}

#[cfg(feature = "server")]
impl From<Severity> for lsp_types::DiagnosticSeverity {
  fn from(severity: Severity) -> Self {
    match severity {
      Severity::Error => Self::ERROR,
      Severity::Warning => Self::WARNING,
    }
  }
}
