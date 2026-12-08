use super::*;

#[derive(Clone)]
pub(crate) struct Capture {
  pub(crate) range: Range<usize>,
  pub(crate) tokens: Vec<(SyntaxKind, String)>,
}
