use super::*;

#[derive(Debug, Default)]
pub(crate) struct Injections {
  pub(crate) modes: HashMap<usize, String>,
  pub(crate) tokens: HashMap<SyntaxKind, String>,
}

impl Injections {
  pub(crate) fn is_empty(&self) -> bool {
    self.modes.is_empty() && self.tokens.is_empty()
  }

  pub(crate) fn mode(&self, mode: usize) -> Option<&str> {
    self.modes.get(&mode).map(String::as_str)
  }

  pub(crate) fn token(&self, kind: SyntaxKind) -> Option<&str> {
    self.tokens.get(&kind).map(String::as_str)
  }
}
