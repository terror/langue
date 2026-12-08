use super::*;

#[derive(Debug, PartialEq)]
pub(crate) enum RustChild<'src> {
  Node(&'src str),
  Tokens(Vec<SyntaxKind>),
}
