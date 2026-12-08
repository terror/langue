use super::*;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Exports<'a> {
  project: &'a Project<lsp_types::Url, Document>,
}

impl<'a> Exports<'a> {
  fn definitions(
    self,
    definitions: Vec<(FileId, usize)>,
  ) -> Vec<&'a DefinitionData> {
    definitions
      .into_iter()
      .filter_map(|(file, definition)| {
        Some(&self.project.get(file)?.index().definitions[definition])
      })
      .collect()
  }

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

  pub(crate) fn import_template(
    self,
    language: &Language,
  ) -> Option<(String, Range<usize>)> {
    self
      .project
      .iter()
      .find_map(|(_, _, document)| document.import_template(language))
  }

  pub(crate) fn importable(
    self,
    uri: &lsp_types::Url,
    reference: &Reference,
  ) -> Vec<&'a lsp_types::Url> {
    self.project.id(uri).map_or_default(|file| {
      self
        .project
        .importable(file, reference)
        .into_iter()
        .filter_map(|file| self.project.path(file))
        .collect()
    })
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

  pub(crate) fn members(
    self,
    uri: &lsp_types::Url,
    qualifier: usize,
  ) -> Vec<&'a DefinitionData> {
    self.project.id(uri).map_or_default(|file| {
      self.definitions(self.project.visible_members(file, qualifier))
    })
  }

  pub(crate) fn new(project: &'a Project<lsp_types::Url, Document>) -> Self {
    Self { project }
  }

  pub(crate) fn paths(self, uri: &lsp_types::Url) -> Vec<String> {
    self
      .project
      .iter()
      .filter(|(_, path, _)| *path != uri)
      .filter_map(|(_, path, _)| uri.make_relative(path))
      .collect()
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

  pub(crate) fn visible(self, uri: &lsp_types::Url) -> Vec<&'a DefinitionData> {
    self
      .project
      .id(uri)
      .map_or_default(|file| self.definitions(self.project.visible(file)))
  }
}
