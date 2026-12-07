use super::*;

#[derive(Debug)]
pub(crate) struct Branch {
  pub(crate) prefixes: Prefixes,
  pub(crate) term: Term,
}
