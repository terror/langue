use super::*;

#[derive(Debug)]
pub(crate) struct Alternative<'src> {
  pub(crate) annotations: Vec<Annotation<'src>>,
  pub(crate) expression: Expression<'src>,
  pub(crate) label: Option<Token<'src>>,
}
