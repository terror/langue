use super::*;

#[derive(Debug)]
pub struct KindDeclaration<'src> {
  pub(crate) annotations: Vec<Annotation<'src>>,
  pub name: Token<'src>,
  pub(crate) visibility: Visibility,
}
