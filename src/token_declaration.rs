use super::*;

#[derive(Debug)]
pub(crate) struct TokenDeclaration<'src> {
  pub(crate) annotations: Vec<Annotation<'src>>,
  pub(crate) name: Token<'src>,
  pub(crate) regex: Token<'src>,
  pub(crate) trivia: bool,
}
