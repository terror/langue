use super::*;

pub trait Hooks: Send + Sync + 'static {
  fn hover(&self, _token: &SyntaxToken) -> Option<String> {
    None
  }

  fn validate(
    &self,
    _semantics: &Semantics,
    _diagnostics: &mut Vec<Diagnostic>,
  ) {
  }
}

impl Hooks for () {}
