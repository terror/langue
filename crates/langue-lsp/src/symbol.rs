use super::*;

#[derive(Clone, Debug)]
pub(crate) struct Symbol {
  pub(crate) kind: usize,
  pub(crate) location: lsp_types::Location,
  pub(crate) token: SyntaxKind,
}
