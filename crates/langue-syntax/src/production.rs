use super::*;

#[derive(Debug)]
pub(crate) struct Production {
  pub(crate) branches: Vec<(Option<SyntaxKind>, Branch)>,
  pub(crate) dispatch: Dispatch,
  pub(crate) follow: Prefixes,
  pub(crate) kind: Option<SyntaxKind>,
  pub(crate) operator_dispatch: Dispatch,
  pub(crate) operators: Vec<Operator>,
  pub(crate) prefix: Vec<Operator>,
  pub(crate) site: usize,
}
