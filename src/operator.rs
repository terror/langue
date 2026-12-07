use super::*;

#[derive(Debug)]
pub(crate) struct Operator {
  pub(crate) branch: Branch,
  pub(crate) kind: SyntaxKind,
  pub(crate) left: bool,
  pub(crate) precedence: u32,
}
