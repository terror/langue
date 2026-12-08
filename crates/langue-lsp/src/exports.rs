use super::*;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Exports<'a> {
  project: &'a Project<lsp_types::Url, Document>,
}

impl<'a> Exports<'a> {
  pub(crate) fn diagnostics(
    self,
    language: &Language,
    uri: &lsp_types::Url,
    parse: &Parse,
  ) -> Vec<Diagnostic> {
    self
      .project
      .id(uri)
      .map_or_default(|file| self.project.diagnostics(language, file, parse))
  }

  pub(crate) fn location(
    self,
    file: FileId,
    range: Range<usize>,
  ) -> Option<lsp_types::Location> {
    Some(lsp_types::Location::new(
      self.project.path(file)?.clone(),
      self.project.get(file)?.lsp_range(range),
    ))
  }

  pub(crate) fn new(project: &'a Project<lsp_types::Url, Document>) -> Self {
    Self { project }
  }

  pub(crate) fn resolve(
    self,
    uri: &lsp_types::Url,
    reference: &Reference,
  ) -> Option<Symbol> {
    let (file, definition) =
      self.project.resolve(self.project.id(uri)?, reference)?;

    let document = self.project.get(file)?;

    Some(document.symbol_of(
      &document.index().definitions[definition],
      self.project.path(file)?,
    ))
  }
}
