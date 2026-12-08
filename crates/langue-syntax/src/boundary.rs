use super::*;

pub(crate) struct Boundary {
  pub(crate) accept: Option<(SyntaxKind, usize)>,
  pub(crate) bytes: Vec<u8>,
  pub(crate) children: Vec<(u8, usize)>,
  pub(crate) state: StateID,
}
