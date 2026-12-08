use super::*;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Entry<'a> {
  pub(crate) diagnostics: &'a [Diagnostic],
  pub(crate) document: &'a Document,
  pub(crate) version: i32,
}
