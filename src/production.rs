use super::*;

#[derive(Debug)]
pub(crate) struct Production {
  pub(crate) branches: Vec<(SyntaxKind, Branch)>,
  pub(crate) follow: Prefixes,
  pub(crate) kind: SyntaxKind,
  pub(crate) operators: Vec<Operator>,
}
