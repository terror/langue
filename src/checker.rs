use super::*;

pub struct Checker;

impl Hooks for Checker {
  fn validate(&self, root: &SyntaxNode, diagnostics: &mut Vec<Diagnostic>) {
    *diagnostics = check(&root.to_string());
  }
}
