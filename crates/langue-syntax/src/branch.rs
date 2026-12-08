use super::*;

#[derive(Debug)]
pub(crate) struct Branch {
  pub(crate) point: usize,
  pub(crate) prefixes: Prefixes,
  pub(crate) term: Term,
}
