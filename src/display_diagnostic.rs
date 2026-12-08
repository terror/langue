use super::*;

pub(crate) struct DisplayDiagnostic<'a> {
  pub(crate) diagnostic: &'a Diagnostic,
  pub(crate) source: &'a str,
}

impl Display for DisplayDiagnostic<'_> {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    write!(
      f,
      "{}: {}: {}",
      Position::new(self.source, self.diagnostic.range.start),
      self.diagnostic.severity,
      self.diagnostic.message,
    )
  }
}
