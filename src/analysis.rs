use super::*;

#[derive(Debug, PartialEq)]
pub struct Analysis {
  pub diagnostics: Vec<Diagnostic>,
  pub highlights: Vec<Highlight>,
  pub parse: Parse,
}
