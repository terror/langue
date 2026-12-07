use super::*;

#[derive(Debug)]
pub(crate) struct Definition {
  pub(crate) kind: usize,
  pub(crate) name: String,
  pub(crate) node: Range<usize>,
  pub(crate) range: Range<usize>,
  pub(crate) scope: usize,
  pub(crate) token: SyntaxKind,
}
