use super::*;

#[derive(Debug)]
pub struct LanguageDeclaration<'src> {
  pub name: Token<'src>,
  pub path: Token<'src>,
}
