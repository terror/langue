use super::*;

pub trait Hooks: Send + Sync + 'static {
  fn embedded(&self, _language: &str) -> Option<&dyn Hooks> {
    None
  }

  fn hover(&self, _token: &SyntaxToken) -> Option<String> {
    None
  }

  fn validate(
    &self,
    _semantics: &Semantics,
    _diagnostics: &mut Vec<Diagnostic>,
  ) {
  }

  fn validate_file(
    &self,
    _path: &Path,
    semantics: &Semantics,
    diagnostics: &mut Vec<Diagnostic>,
  ) {
    self.validate(semantics, diagnostics);
  }
}

impl Hooks for () {}
