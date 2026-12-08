use super::*;

#[derive(Debug)]
pub struct Branch {
  pub(crate) prefixes: Prefixes,
  pub(crate) term: Term,
}
