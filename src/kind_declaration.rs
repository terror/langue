use super::*;

#[derive(Debug)]
pub(crate) struct KindDeclaration<'src> {
  pub(crate) name: Token<'src>,
  pub(crate) visibility: Visibility,
}
