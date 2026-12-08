use super::*;

#[derive(Debug)]
pub(crate) struct LanguageDeclaration<'src> {
  pub(crate) name: Token<'src>,
  pub(crate) path: Token<'src>,
}
