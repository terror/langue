use super::*;

#[derive(Debug)]
pub(crate) struct ImportDeclaration<'src> {
  pub(crate) path: Token<'src>,
  pub(crate) range: Range<usize>,
}
