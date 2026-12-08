use super::*;

#[derive(Clone, Debug)]
pub(crate) struct Open {
  pub(crate) diagnostics: Vec<Diagnostic>,
  pub(crate) version: i32,
}
