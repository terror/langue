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
