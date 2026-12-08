use super::*;

#[derive(Clone, Copy, Debug, Display, Eq, IntoStaticStr, PartialEq)]
#[strum(serialize_all = "lowercase")]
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
