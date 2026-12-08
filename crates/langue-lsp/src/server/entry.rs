use super::*;

#[derive(Clone, Debug)]
pub(crate) struct Entry {
  pub(crate) diagnostics: Vec<Diagnostic>,
  pub(crate) document: Document,
  pub(crate) version: i32,
}
