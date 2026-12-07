use super::*;

#[derive(Debug)]
pub(crate) struct Entry {
  pub(crate) diagnostics: Vec<lsp_types::Diagnostic>,
  pub(crate) document: Document,
  pub(crate) version: i32,
}
