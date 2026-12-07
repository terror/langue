use super::*;

#[derive(Debug)]
pub(crate) struct Annotation<'src> {
  pub(crate) arguments: Vec<Vec<Token<'src>>>,
  pub(crate) name: Token<'src>,
}

impl Annotation<'_> {
  pub(crate) fn kind(&self) -> Option<AnnotationKind> {
    self.name.text.parse().ok()
  }
}
