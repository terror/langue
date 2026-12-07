use super::*;

#[derive(Debug)]
pub(crate) struct Export {
  pub(crate) kind: usize,
  pub(crate) location: lsp_types::Location,
}
