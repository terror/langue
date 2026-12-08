use super::*;

pub trait AnnotationsExt<'src> {
  fn builtins(&self) -> impl Iterator<Item = Token<'src>>;

  fn directives(&self) -> impl Iterator<Item = Directive<'src>>;

  fn has(&self, kind: AnnotationKind) -> bool;

  fn highlight(&self) -> Option<Token<'src>>;

  fn injection(&self) -> Option<Token<'src>>;
}

impl<'src> AnnotationsExt<'src> for [Annotation<'src>] {
  fn builtins(&self) -> impl Iterator<Item = Token<'src>> {
    self.directives().flat_map(|directive| match directive {
      Directive::Builtin { names } => names,
      _ => Vec::new(),
    })
  }

  fn directives(&self) -> impl Iterator<Item = Directive<'src>> {
    self.iter().filter_map(Annotation::directive)
  }

  fn has(&self, kind: AnnotationKind) -> bool {
    self
      .iter()
      .any(|annotation| annotation.kind() == Some(kind))
  }

  fn highlight(&self) -> Option<Token<'src>> {
    self.directives().find_map(|directive| match directive {
      Directive::Highlight { name } => Some(name),
      _ => None,
    })
  }

  fn injection(&self) -> Option<Token<'src>> {
    self.directives().find_map(|directive| match directive {
      Directive::Inject { language } => Some(language),
      _ => None,
    })
  }
}
