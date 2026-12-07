use super::*;

#[derive(Debug, Default)]
pub(crate) struct Workspace {
  entries: BTreeMap<lsp_types::Url, Entry>,
  exports: Exports,
  extensions: BTreeSet<String>,
  files: BTreeMap<lsp_types::Url, Document>,
  folders: Vec<PathBuf>,
}

impl Workspace {
  pub(crate) fn add_folders(
    &mut self,
    folders: impl IntoIterator<Item = PathBuf>,
  ) {
    self.folders.extend(folders);
  }

  fn document(&self, uri: &lsp_types::Url) -> Option<&Document> {
    self
      .entries
      .get(uri)
      .map(|entry| &entry.document)
      .or_else(|| self.files.get(uri))
  }

  fn documents(&self) -> impl Iterator<Item = (&lsp_types::Url, &Document)> {
    self
      .entries
      .iter()
      .map(|(uri, entry)| (uri, &entry.document))
      .chain(&self.files)
  }

  pub(crate) fn entry(&self, uri: &lsp_types::Url) -> Option<&Entry> {
    self.entries.get(&Self::normalize(uri))
  }

  pub(crate) fn exports(&self) -> &Exports {
    &self.exports
  }

  fn extension(path: &Path) -> Option<&str> {
    path.extension()?.to_str()
  }

  pub(crate) fn highlights(
    &self,
    uri: &lsp_types::Url,
    position: lsp_types::Position,
  ) -> Vec<lsp_types::DocumentHighlight> {
    let uri = &Self::normalize(uri);

    let Some(symbol) = self.symbol(uri, position) else {
      return Vec::new();
    };

    self
      .occurrences(uri, position, true)
      .into_iter()
      .filter(|location| location.uri == *uri)
      .map(|location| lsp_types::DocumentHighlight {
        kind: Some(if location == symbol.location {
          lsp_types::DocumentHighlightKind::WRITE
        } else {
          lsp_types::DocumentHighlightKind::READ
        }),
        range: location.range,
      })
      .collect()
  }

  fn load(
    &self,
    language: &Language,
    uri: &lsp_types::Url,
  ) -> Option<Document> {
    let path = uri.to_file_path().ok()?;

    let extension = Self::extension(&path)?;

    if !self.extensions.contains(extension) || !self.walked(&path) {
      return None;
    }

    Self::read(language, &path)
  }

  pub(crate) fn normalize(uri: &lsp_types::Url) -> lsp_types::Url {
    let Ok(path) = uri.to_file_path() else {
      return uri.clone();
    };

    lsp_types::Url::from_file_path(path).unwrap_or_else(|()| uri.clone())
  }

  pub(crate) fn occurrences(
    &self,
    uri: &lsp_types::Url,
    position: lsp_types::Position,
    include_definition: bool,
  ) -> Vec<lsp_types::Location> {
    let uri = &Self::normalize(uri);

    let Some(symbol) = self.symbol(uri, position) else {
      return Vec::new();
    };

    include_definition
      .then(|| symbol.location.clone())
      .into_iter()
      .chain(self.documents().flat_map(|(uri, document)| {
        document.references(&symbol.location, uri, &self.exports)
      }))
      .collect()
  }

  fn read(language: &Language, path: &Path) -> Option<Document> {
    Some(Document::new(language, &fs::read_to_string(path).ok()?))
  }

  fn refresh(
    &mut self,
    language: &Language,
    hooks: &dyn Hooks,
    uris: &[lsp_types::Url],
  ) {
    self.exports = Exports::new(language, self.documents());

    for uri in uris {
      if let Some(entry) = self.entries.get_mut(uri) {
        entry.diagnostics =
          entry
            .document
            .diagnostics(language, hooks, uri, &self.exports);
      }
    }
  }

  pub(crate) fn reload(
    &mut self,
    language: &Language,
    hooks: &dyn Hooks,
    uris: impl IntoIterator<Item = lsp_types::Url>,
  ) -> Vec<lsp_types::Url> {
    for uri in uris {
      let uri = Self::normalize(&uri);

      if self.entries.contains_key(&uri) {
        continue;
      }

      match self.load(language, &uri) {
        Some(document) => {
          self.files.insert(uri, document);
        }
        None => {
          self.files.remove(&uri);
        }
      }
    }

    let uris = self
      .entries
      .keys()
      .cloned()
      .collect::<Vec<lsp_types::Url>>();

    self.refresh(language, hooks, &uris);

    uris
  }

  pub(crate) fn rename(
    &self,
    language: &Language,
    uri: &lsp_types::Url,
    position: lsp_types::Position,
    name: &str,
  ) -> jsonrpc::Result<Option<lsp_types::WorkspaceEdit>> {
    let uri = &Self::normalize(uri);

    let Some(symbol) = self.symbol(uri, position) else {
      return Ok(None);
    };

    if !language.lexes_as(name, symbol.token) {
      return Err(jsonrpc::Error::invalid_params(format!(
        "`{name}` is not a valid `{}`",
        language.name(symbol.token),
      )));
    }

    let mut changes =
      HashMap::<lsp_types::Url, Vec<lsp_types::TextEdit>>::new();

    for location in self.occurrences(uri, position, true) {
      changes
        .entry(location.uri)
        .or_default()
        .push(lsp_types::TextEdit::new(location.range, name.into()));
    }

    Ok(Some(lsp_types::WorkspaceEdit::new(changes)))
  }

  fn scan(&mut self, language: &Language, uri: &lsp_types::Url) -> bool {
    let Ok(path) = uri.to_file_path() else {
      return false;
    };

    let Some(extension) = Self::extension(&path) else {
      return false;
    };

    let extension = extension.to_owned();

    if !self.extensions.insert(extension.clone()) {
      return false;
    }

    for folder in &self.folders {
      for entry in ignore::Walk::new(folder).flatten() {
        let path = entry.path();

        if Self::extension(path) == Some(&extension)
          && let Ok(uri) = lsp_types::Url::from_file_path(path)
          && !self.entries.contains_key(&uri)
          && let Some(document) = Self::read(language, path)
        {
          self.files.insert(uri, document);
        }
      }
    }

    true
  }

  fn symbol(
    &self,
    uri: &lsp_types::Url,
    position: lsp_types::Position,
  ) -> Option<Symbol> {
    self
      .entries
      .get(uri)?
      .document
      .symbol(position, uri, &self.exports)
  }

  pub(crate) fn update(
    &mut self,
    language: &Language,
    hooks: &dyn Hooks,
    uri: &lsp_types::Url,
    f: impl FnOnce(Option<Entry>) -> Option<Entry>,
  ) -> Vec<lsp_types::Url> {
    let uri = &Self::normalize(uri);

    let before = self
      .document(uri)
      .map_or_default(|document| document.exports(language));

    let entry = f(self.entries.remove(uri));

    let scanned = if let Some(entry) = entry {
      self.files.remove(uri);
      self.entries.insert(uri.clone(), entry);
      self.scan(language, uri)
    } else {
      if let Some(document) = self.load(language, uri) {
        self.files.insert(uri.clone(), document);
      }
      false
    };

    let after = self
      .document(uri)
      .map_or_default(|document| document.exports(language));

    let others = if before != after || scanned {
      self
        .entries
        .keys()
        .filter(|other| *other != uri)
        .cloned()
        .collect()
    } else {
      Vec::new()
    };

    let uris = iter::once(uri.clone())
      .chain(others)
      .collect::<Vec<lsp_types::Url>>();

    self.refresh(language, hooks, &uris);

    uris
  }

  fn walked(&self, path: &Path) -> bool {
    self
      .folders
      .iter()
      .filter(|folder| path.starts_with(folder))
      .any(|folder| {
        let target = path.to_owned();

        ignore::WalkBuilder::new(folder)
          .filter_entry(move |entry| target.starts_with(entry.path()))
          .build()
          .flatten()
          .any(|entry| entry.path() == path)
      })
  }
}
