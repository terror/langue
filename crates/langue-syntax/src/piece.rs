use super::*;

pub(crate) struct Piece {
  pub(crate) element: SyntaxElement,
  pub(crate) key: u64,
  pub(crate) leading: String,
}

impl Piece {
  pub(crate) fn text(&self) -> String {
    format!("{}{}", self.leading, self.element)
  }
}
