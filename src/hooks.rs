use super::*;

pub trait Hooks: Send + Sync + 'static {
  fn hover(&self, _token: &SyntaxToken) -> Option<String> {
    None
  }

  fn validate(&self, _root: &SyntaxNode) -> Vec<Diagnostic> {
    Vec::new()
  }
}

impl Hooks for () {}
