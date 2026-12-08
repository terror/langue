use super::*;

pub struct Checker;

impl Hooks for Checker {
  fn validate(&self, semantics: &Semantics, diagnostics: &mut Vec<Diagnostic>) {
    *diagnostics = check(&semantics.root().to_string());
  }
}
