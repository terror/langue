use super::*;

#[derive(Debug)]
pub(crate) struct Branch {
  pub(crate) expression: Expr,
  pub(crate) prefixes: Prefixes,
}
