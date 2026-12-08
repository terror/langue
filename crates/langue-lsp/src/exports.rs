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

  pub(crate) fn neighbors(
    self,
    language: &Language,
    uri: &lsp_types::Url,
  ) -> Vec<&'a lsp_types::Url> {
    let Some(file) = self.project.id(uri) else {
      return Vec::new();
    };

    self
      .project
      .iter()
      .filter(|(other, path, _)| {
        *other != file
          && (!language.imports
            || self.project.imports(file).any(|import| import == *path)
            || self.project.imports(*other).any(|import| import == uri))
      })
      .map(|(_, path, _)| path)
      .collect()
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

  pub(crate) fn relocate(
    self,
    language: &Language,
    uri: &lsp_types::Url,
    definition: usize,
    target: &lsp_types::Url,
  ) -> Option<lsp_types::WorkspaceEdit> {
    let edits = relocate(
      language,
      self.project,
      self.project.id(uri)?,
      definition,
      target.clone(),
      lsp_types::Url::make_relative,
    )?;

    let edits = edits
      .into_iter()
      .map(|(uri, edits)| {
        let document = self
          .project
          .id(&uri)
          .and_then(|file| self.project.get(file));

        let edits = edits
          .into_iter()
          .map(|edit| {
            lsp_types::TextEdit::new(
              document
                .map_or_default(|document| document.lsp_range(edit.range)),
              edit.text,
            )
          })
          .collect::<Vec<lsp_types::TextEdit>>();

        (uri, edits)
      })
      .collect::<Vec<(lsp_types::Url, Vec<lsp_types::TextEdit>)>>();

    if self.project.id(target).is_some() {
      return Some(lsp_types::WorkspaceEdit::new(edits.into_iter().collect()));
    }

    let create = lsp_types::DocumentChangeOperation::Op(
      lsp_types::ResourceOp::Create(lsp_types::CreateFile {
        annotation_id: None,
        options: None,
        uri: target.clone(),
      }),
    );

    let changes = edits.into_iter().map(|(uri, edits)| {
      lsp_types::DocumentChangeOperation::Edit(lsp_types::TextDocumentEdit {
        edits: edits.into_iter().map(lsp_types::OneOf::Left).collect(),
        text_document: lsp_types::OptionalVersionedTextDocumentIdentifier {
          uri,
          version: None,
        },
      })
    });

    Some(lsp_types::WorkspaceEdit {
      document_changes: Some(lsp_types::DocumentChanges::Operations(
        iter::once(create).chain(changes).collect(),
      )),
      ..lsp_types::WorkspaceEdit::default()
    })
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
