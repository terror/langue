use super::*;

#[derive(Debug)]
pub(crate) struct KindDeclaration<'src> {
  pub(crate) annotations: Vec<Annotation<'src>>,
  pub(crate) name: Token<'src>,
  pub(crate) visibility: Visibility,
}
