use super::*;

#[derive(Debug)]
pub(crate) struct Operator {
  pub(crate) branch: Branch,
  pub(crate) fixity: Fixity,
  pub(crate) kind: SyntaxKind,
  pub(crate) precedence: u32,
}
