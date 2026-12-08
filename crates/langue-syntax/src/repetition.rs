use super::*;

#[derive(Debug)]
pub(crate) struct Repetition {
  pub(crate) dispatch: Dispatch,
  pub(crate) enter: Prefixes,
  pub(crate) exit: Prefixes,
  pub(crate) operator: TokenKind,
  pub(crate) point: usize,
  pub(crate) site: usize,
  pub(crate) term: Box<Term>,
}
