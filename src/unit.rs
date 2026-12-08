use super::*;

pub(crate) struct Unit {
  pub(crate) index: Index,
  pub(crate) parse: Parse,
}

impl Unit {
  pub(crate) fn diagnostics<P: Clone + Ord>(
    &self,
    language: &Language,
    hooks: &dyn Hooks,
    project: &Project<P, Self>,
    file: FileId,
  ) -> Vec<Diagnostic> {
    let mut diagnostics = self
      .parse
      .errors
      .iter()
      .cloned()
      .chain(self.index.diagnostics(language, &self.parse, |reference| {
        project.resolve(file, reference).is_some()
      }))
      .chain(project.diagnostics(language, file, &self.parse))
      .collect::<Vec<Diagnostic>>();

    hooks.validate(
      &Semantics::from_index(language, &self.parse, &self.index),
      &mut diagnostics,
    );

    diagnostics.sort_by_key(|diagnostic| diagnostic.range.start);

    diagnostics
  }

  pub(crate) fn new(language: &Language, text: &str) -> Self {
    let parse = language.parse(text);

    Self {
      index: Index::new(language, &parse),
      parse,
    }
  }
}

impl AsRef<Parse> for Unit {
  fn as_ref(&self) -> &Parse {
    &self.parse
  }
}

impl AsRef<Index> for Unit {
  fn as_ref(&self) -> &Index {
    &self.index
  }
}
