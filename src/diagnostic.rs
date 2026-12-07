use super::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Diagnostic {
  pub message: String,
  pub range: Range<usize>,
}

impl From<CompileError<'_>> for Diagnostic {
  fn from(error: CompileError) -> Self {
    Self {
      message: error.to_string(),
      range: error.token.offset..error.token.offset + error.token.length,
    }
  }
}
