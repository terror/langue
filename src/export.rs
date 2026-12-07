use super::*;

#[derive(Debug)]
pub(crate) struct Export {
  pub(crate) kind: usize,
  pub(crate) uri: lsp_types::Url,
}
