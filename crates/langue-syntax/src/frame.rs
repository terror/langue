use super::*;

#[derive(Clone, Copy)]
pub(crate) struct Frame {
  pub(crate) accept: Option<(SyntaxKind, usize)>,
  pub(crate) depth: usize,
  pub(crate) node: usize,
  pub(crate) path: Option<usize>,
  pub(crate) state: StateID,
}
