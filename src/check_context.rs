use super::*;

#[derive(Debug)]
pub struct CheckContext {
  pub(crate) diagnostics: Vec<Diagnostic>,
}

impl CheckContext {
  pub fn push(&mut self, diagnostic: Diagnostic) {
    self.diagnostics.push(diagnostic);
  }
}
