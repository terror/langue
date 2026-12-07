use super::*;

#[derive(Debug, Default)]
pub(crate) struct Workspace {
  entries: BTreeMap<lsp_types::Url, Entry>,
  exports: Exports,
}

impl Workspace {
  pub(crate) fn entry(&self, uri: &lsp_types::Url) -> Option<&Entry> {
    self.entries.get(uri)
  }

  pub(crate) fn exports(&self) -> &Exports {
    &self.exports
  }

  pub(crate) fn highlights(
    &self,
    uri: &lsp_types::Url,
    position: lsp_types::Position,
  ) -> Vec<lsp_types::DocumentHighlight> {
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

  pub(crate) fn occurrences(
    &self,
    uri: &lsp_types::Url,
    position: lsp_types::Position,
    include_definition: bool,
  ) -> Vec<lsp_types::Location> {
    let Some(symbol) = self.symbol(uri, position) else {
      return Vec::new();
    };

    include_definition
      .then(|| symbol.location.clone())
      .into_iter()
      .chain(self.entries.iter().flat_map(|(uri, entry)| {
        entry
          .document
          .references(&symbol.location, uri, &self.exports)
      }))
      .collect()
  }

  pub(crate) fn rename(
    &self,
    language: &Language,
    uri: &lsp_types::Url,
    position: lsp_types::Position,
    name: &str,
  ) -> jsonrpc::Result<Option<lsp_types::WorkspaceEdit>> {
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
    let entry = self.entries.remove(uri);

    let before = entry
      .as_ref()
      .map_or_default(|entry| entry.document.exports(language));

    let entry = f(entry);

    let after = entry
      .as_ref()
      .map_or_default(|entry| entry.document.exports(language));

    if let Some(entry) = entry {
      self.entries.insert(uri.clone(), entry);
    }

    let uris = iter::once(uri.clone())
      .chain(
        self
          .entries
          .keys()
          .filter(|other| before != after && *other != uri)
          .cloned(),
      )
      .collect::<Vec<lsp_types::Url>>();

    self.exports = Exports::new(language, &self.entries);

    for uri in &uris {
      if let Some(entry) = self.entries.get_mut(uri) {
        entry.diagnostics =
          entry
            .document
            .diagnostics(language, hooks, uri, &self.exports);
      }
    }

    uris
  }
}
