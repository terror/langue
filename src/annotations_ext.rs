use super::*;

pub(crate) trait AnnotationsExt<'src> {
  fn directives(&self) -> impl Iterator<Item = Directive<'src>>;

  fn has(&self, kind: AnnotationKind) -> bool;
}

impl<'src> AnnotationsExt<'src> for [Annotation<'src>] {
  fn directives(&self) -> impl Iterator<Item = Directive<'src>> {
    self.iter().filter_map(Annotation::directive)
  }

  fn has(&self, kind: AnnotationKind) -> bool {
    self
      .iter()
      .any(|annotation| annotation.kind() == Some(kind))
  }
}
