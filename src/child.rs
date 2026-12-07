use super::*;

#[derive(Debug, PartialEq)]
pub(crate) enum Child<'src> {
  Node(&'src str),
  Tokens(Vec<SyntaxKind>),
}
