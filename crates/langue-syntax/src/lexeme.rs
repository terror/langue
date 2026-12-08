use super::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Lexeme {
  pub kind: SyntaxKind,
  pub range: Range<usize>,
}
