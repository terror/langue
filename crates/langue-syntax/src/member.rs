use super::*;

#[derive(Clone, Copy)]
pub(crate) struct Member {
  pub(crate) accept: Option<(SyntaxKind, usize)>,
  pub(crate) length: usize,
  pub(crate) token: usize,
}
