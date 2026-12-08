use super::*;

#[derive(Debug)]
pub(crate) struct Repetition {
  pub(crate) enter: Prefixes,
  pub(crate) exit: Prefixes,
  pub(crate) operator: TokenKind,
  pub(crate) term: Box<Term>,
}
