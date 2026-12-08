use super::*;

#[derive(Debug, PartialEq)]
pub enum RewriteError {
  Replacement(Vec<Diagnostic>),
  Syntax {
    errors: Vec<Diagnostic>,
    output: String,
  },
}
