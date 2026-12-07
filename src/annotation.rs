use super::*;

#[derive(Debug)]
pub(crate) struct Annotation<'src> {
  pub(crate) arguments: Vec<Vec<Token<'src>>>,
  pub(crate) name: Token<'src>,
}
