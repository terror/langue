use super::*;

#[derive(Clone, Debug)]
pub(crate) struct Workspace {
  documents: BTreeMap<lsp_types::Url, Source>,
  exports: Exports,
  extensions: BTreeSet<String>,
  folders: Vec<PathBuf>,
}

impl Workspace {
  pub(crate) fn add_folders(
    &mut self,
    folders: impl IntoIterator<Item = PathBuf>,
  ) {
    self.folders.extend(folders);
  }

  pub(crate) fn change(
    &mut self,
    language: &Language,
    hooks: &dyn Hooks,
    uri: &lsp_types::Url,
    changes: Vec<lsp_types::TextDocumentContentChangeEvent>,
    version: i32,
  ) -> Vec<lsp_types::Url> {
    let uri = &Self::normalize(uri);

    let before = self.exported(language, uri);

    let Some(Source::Open(entry)) = self.documents.get_mut(uri) else {
      return Vec::new();
    };

    entry.document.change(language, changes);
    entry.version = version;

    self.settle(language, hooks, uri, &before, false)
  }

  pub(crate) fn close(
    &mut self,
    language: &Language,
    hooks: &dyn Hooks,
    uri: &lsp_types::Url,
  ) -> Vec<lsp_types::Url> {
    let uri = &Self::normalize(uri);

    let before = self.exported(language, uri);

    self.sync(language, uri);

    self.settle(language, hooks, uri, &before, false)
  }

  fn documents(&self) -> impl Iterator<Item = (&lsp_types::Url, &Document)> {
    self
      .documents
      .iter()
      .map(|(uri, source)| (uri, source.document()))
  }

  pub(crate) fn entry(&self, uri: &lsp_types::Url) -> Option<&Entry> {
    self.documents.get(&Self::normalize(uri))?.entry()
  }

  fn export(
    &mut self,
    language: &Language,
    uri: &lsp_types::Url,
    before: &BTreeSet<(String, usize)>,
  ) {
    self.exports.remove(uri, before);

    if let Some(source) = self.documents.get(uri) {
      self.exports.insert(language, uri, source.document());
    }
  }

  fn exported(
    &self,
    language: &Language,
    uri: &lsp_types::Url,
  ) -> BTreeSet<(String, usize)> {
    self
      .documents
      .get(uri)
      .map_or_default(|source| source.document().exports(language))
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

    let Some(entry) = self.documents.get(uri).and_then(Source::entry) else {
      return Vec::new();
    };

    let Some(symbol) = entry.document.symbol(position, uri, &self.exports)
    else {
      return Vec::new();
    };

    iter::once(symbol.location.clone())
      .chain(
        entry
          .document
          .references(&symbol.location, uri, &self.exports),
      )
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

  fn is_open(&self, uri: &lsp_types::Url) -> bool {
    matches!(self.documents.get(uri), Some(Source::Open(_)))
  }

  fn load(
    &self,
    language: &Language,
    uri: &lsp_types::Url,
  ) -> Option<Document> {
    let path = uri.to_path()?;

    let extension = Self::extension(&path)?;

    if !self.extensions.contains(extension) || !self.walked(&path) {
      return None;
    }

    Self::read(language, &path)
  }

  pub(crate) fn new(language: &Language) -> Self {
    Self {
      documents: BTreeMap::new(),
      exports: Exports::new(language, iter::empty()),
      extensions: BTreeSet::new(),
      folders: Vec::new(),
    }
  }

  pub(crate) fn normalize(uri: &lsp_types::Url) -> lsp_types::Url {
    let Some(path) = uri.to_path() else {
      return uri.clone();
    };

    lsp_types::Url::from_path(&path).unwrap_or_else(|| uri.clone())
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

  pub(crate) fn open(
    &mut self,
    language: &Language,
    hooks: &dyn Hooks,
    uri: &lsp_types::Url,
    text: &str,
    version: i32,
  ) -> Vec<lsp_types::Url> {
    let uri = &Self::normalize(uri);

    let before = self.exported(language, uri);

    self.documents.insert(
      uri.clone(),
      Source::Open(Entry {
        diagnostics: Vec::new(),
        document: Document::new(language, text),
        version,
      }),
    );

    let scanned = self.scan(language, uri);

    self.settle(language, hooks, uri, &before, scanned)
  }

  fn opened(&self) -> Vec<lsp_types::Url> {
    self
      .documents
      .keys()
      .filter(|uri| self.is_open(uri))
      .cloned()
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
    for uri in uris {
      if let Some(Source::Open(entry)) = self.documents.get_mut(uri) {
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

      if !self.is_open(&uri) {
        let before = self.exported(language, &uri);

        self.sync(language, &uri);

        self.export(language, &uri, &before);
      }
    }

    let uris = self.opened();

    self.refresh(language, hooks, &uris);

    uris
  }

  pub(crate) fn rename(
    &self,
    language: &Language,
    uri: &lsp_types::Url,
    position: lsp_types::Position,
    name: &str,
  ) -> Result<Option<lsp_types::WorkspaceEdit>, String> {
    let uri = &Self::normalize(uri);

    let Some(symbol) = self.symbol(uri, position) else {
      return Ok(None);
    };

    if !language.lexes_as(name, symbol.token) {
      return Err(format!(
        "`{name}` is not a valid `{}`",
        language.name(symbol.token),
      ));
    }

    let mut changes =
      HashMap::<lsp_types::Url, Vec<lsp_types::TextEdit>>::new();

    for location in self.occurrences(uri, position, true) {
      changes
        .entry(location.uri)
        .or_default()
        .push(lsp_types::TextEdit::new(location.range, name.into()));
    }

    for (uri, edits) in &changes {
      let Some(source) = self.documents.get(uri) else {
        continue;
      };

      if let Some(message) = source.document().rename_conflict(language, edits)
      {
        return Err(message);
      }
    }

    Ok(Some(lsp_types::WorkspaceEdit::new(changes)))
  }

  fn scan(&mut self, language: &Language, uri: &lsp_types::Url) -> bool {
    let Some(path) = uri.to_path() else {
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
          && let Some(uri) = lsp_types::Url::from_path(path)
          && !self.is_open(&uri)
          && let Some(document) = Self::read(language, path)
        {
          self.documents.insert(uri, Source::Disk(document));
        }
      }
    }

    true
  }

  fn settle(
    &mut self,
    language: &Language,
    hooks: &dyn Hooks,
    uri: &lsp_types::Url,
    before: &BTreeSet<(String, usize)>,
    scanned: bool,
  ) -> Vec<lsp_types::Url> {
    if scanned {
      self.exports = Exports::new(language, self.documents());
    } else {
      self.export(language, uri, before);
    }

    let others = if *before != self.exported(language, uri) || scanned {
      self
        .opened()
        .into_iter()
        .filter(|other| other != uri)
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

  fn symbol(
    &self,
    uri: &lsp_types::Url,
    position: lsp_types::Position,
  ) -> Option<Symbol> {
    self.documents.get(uri)?.entry()?.document.symbol(
      position,
      uri,
      &self.exports,
    )
  }

  pub(crate) fn symbols(
    &self,
    language: &Language,
    query: &str,
  ) -> Vec<lsp_types::WorkspaceSymbol> {
    self
      .documents()
      .flat_map(|(uri, document)| {
        document.workspace_symbols(language, uri, query)
      })
      .collect()
  }

  fn sync(&mut self, language: &Language, uri: &lsp_types::Url) {
    match self.load(language, uri) {
      Some(document) => {
        self.documents.insert(uri.clone(), Source::Disk(document));
      }
      None => {
        self.documents.remove(uri);
      }
    }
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

#[cfg(test)]
mod tests {
  use {
    super::*,
    hegel::generators,
    pretty_assertions::assert_eq,
    std::{cmp::Reverse, sync::LazyLock},
  };

  #[hegel::test]
  fn renaming_preserves_resolution(tc: hegel::TestCase) {
    const EXAMPLES: [(&str, &str); 5] = [
      (
        include_str!("../../../examples/graphql.langue"),
        include_str!("../../../examples/graphql.graphql"),
      ),
      (
        include_str!("../../../examples/just.langue"),
        include_str!("../../../examples/just.just"),
      ),
      (
        include_str!("../../../examples/langue.langue"),
        include_str!("../../../examples/lua.langue"),
      ),
      (
        include_str!("../../../examples/lua.langue"),
        include_str!("../../../examples/lua.lua"),
      ),
      (
        include_str!("../../../examples/modules.langue"),
        include_str!("../../../examples/modules.mod"),
      ),
    ];

    static LANGUAGES: LazyLock<Vec<Language>> = LazyLock::new(|| {
      EXAMPLES
        .iter()
        .map(|(grammar, _)| grammar.parse().unwrap())
        .collect()
    });

    fn resolutions(
      language: &Language,
      text: &str,
    ) -> Vec<(Option<usize>, Option<usize>)> {
      Index::new(language, &language.parse(text))
        .references
        .iter()
        .map(|reference| match reference.resolved {
          Some(definition) => (Some(definition), None),
          None => (None, reference.builtin),
        })
        .collect()
    }

    let example =
      tc.draw(generators::integers::<usize>().max_value(EXAMPLES.len() - 1));

    let language = &LANGUAGES[example];

    let source = EXAMPLES[example].1;

    let uri = "file:///foo".parse::<lsp_types::Url>().unwrap();

    let mut workspace = Workspace::new(language);

    workspace.open(language, &(), &uri, source, 1);

    let document = &workspace.entry(&uri).unwrap().document;

    let definitions = &document.index().definitions;

    let definition = &definitions[tc
      .draw(generators::integers::<usize>().max_value(definitions.len() - 1))];

    let name = tc.draw(
      generators::text()
        .alphabet("abcdefghijklmnopqrstuvwxyz")
        .min_size(4)
        .max_size(8),
    );

    tc.assume(!source.contains(&name));

    let position = document.lsp_range(definition.range.clone()).start;

    let Ok(Some(edit)) = workspace.rename(language, &uri, position, &name)
    else {
      tc.reject();
    };

    let mut edits = edit.changes.unwrap().remove(&uri).unwrap();

    edits.sort_by_key(|edit| Reverse(edit.range.start));

    let mut rope = Rope::from_str(source);

    for edit in edits {
      let edit = rope.edit(lsp_types::TextDocumentContentChangeEvent {
        range: Some(edit.range),
        range_length: None,
        text: edit.new_text,
      });

      rope.apply(&edit);
    }

    assert_eq!(
      resolutions(language, &rope.to_string()),
      resolutions(language, source),
    );
  }
}
