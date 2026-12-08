use super::*;

#[derive(Debug)]
pub struct CheckContext<'a> {
  pub(crate) diagnostics: Vec<Diagnostic>,
  pub(crate) semantics: &'a Semantics<'a>,
}

impl<'a> CheckContext<'a> {
  pub fn push(&mut self, diagnostic: Diagnostic) {
    self.diagnostics.push(diagnostic);
  }

  #[must_use]
  pub fn resolve(&self, token: &SyntaxToken) -> Option<Resolution<'a>> {
    self.semantics.resolve(token)
  }

  #[must_use]
  pub fn semantics(&self) -> &'a Semantics<'a> {
    self.semantics
  }
}
