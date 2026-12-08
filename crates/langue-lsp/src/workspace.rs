use super::*;

#[derive(Clone, Debug)]
pub(crate) struct Workspace {
  extensions: BTreeSet<String>,
  folders: Vec<PathBuf>,
  open: BTreeMap<lsp_types::Url, Open>,
  project: Project<lsp_types::Url, Document>,
}

impl Workspace {
  pub(crate) fn add_folders(
    &mut self,
    folders: impl IntoIterator<Item = PathBuf>,
  ) {
    self.folders.extend(folders);
  }

  fn call_item(
    &self,
    language: &Language,
    location: &lsp_types::Location,
  ) -> Option<lsp_types::CallHierarchyItem> {
    let document = self.document(&location.uri)?;

    Some(document.call_item(
      language,
      document.definition_of(location.range)?,
      &location.uri,
    ))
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

    let Some(open) = self.open.get_mut(uri) else {
      return Vec::new();
    };

    open.version = version;

    let Some(file) = self.project.id(uri) else {
      return Vec::new();
    };

    let dirty = self.project.update(language, file, |document| {
      document.change(language, changes);
    });

    self.settle(language, hooks, uri, &dirty)
  }

  pub(crate) fn close(
    &mut self,
    language: &Language,
    hooks: &dyn Hooks,
    uri: &lsp_types::Url,
  ) -> Vec<lsp_types::Url> {
    let uri = &Self::normalize(uri);

    self.open.remove(uri);

    let dirty = self.sync(language, uri);

    self.settle(language, hooks, uri, &dirty)
  }

  fn document(&self, uri: &lsp_types::Url) -> Option<&Document> {
    self.project.get(self.project.id(uri)?)
  }

  fn documents(&self) -> impl Iterator<Item = (&lsp_types::Url, &Document)> {
    self
      .project
      .iter()
      .map(|(_, uri, document)| (uri, document))
  }

  pub(crate) fn entry(&self, uri: &lsp_types::Url) -> Option<Entry<'_>> {
    let uri = &Self::normalize(uri);

    let open = self.open.get(uri)?;

    Some(Entry {
      diagnostics: &open.diagnostics,
      document: self.document(uri)?,
      version: open.version,
    })
  }

  pub(crate) fn exports(&self) -> Exports<'_> {
    Exports::new(&self.project)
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

    let Some(entry) = self.entry(uri) else {
      return Vec::new();
    };

    let exports = self.exports();

    let Some(target) = entry.document.location(position, uri, exports) else {
      return Vec::new();
    };

    let name = self.name(&target);

    iter::once(target.clone())
      .chain(
        entry
          .document
          .references(&target, name.as_deref(), uri, exports),
      )
      .filter(|location| location.uri == *uri)
      .map(|location| lsp_types::DocumentHighlight {
        kind: Some(if location == target {
          lsp_types::DocumentHighlightKind::WRITE
        } else {
          lsp_types::DocumentHighlightKind::READ
        }),
        range: location.range,
      })
      .collect()
  }

  fn imported(&self, uri: &lsp_types::Url) -> bool {
    self
      .open
      .keys()
      .filter_map(|open| self.project.id(open))
      .any(|file| self.project.imports(file).any(|import| import == uri))
  }

  pub(crate) fn incoming_calls(
    &self,
    language: &Language,
    item: &lsp_types::CallHierarchyItem,
  ) -> Vec<lsp_types::CallHierarchyIncomingCall> {
    let target = lsp_types::Location::new(
      Self::normalize(&item.uri),
      item.selection_range,
    );

    let exports = self.exports();

    self
      .documents()
      .flat_map(|(uri, document)| {
        document.incoming_calls(language, &target, uri, exports)
      })
      .collect()
  }

  pub(crate) fn linked_editing_ranges(
    &self,
    uri: &lsp_types::Url,
    position: lsp_types::Position,
  ) -> Option<lsp_types::LinkedEditingRanges> {
    let uri = &Self::normalize(uri);

    let ranges = self
      .occurrences(uri, position, true)
      .into_iter()
      .map(|location| (location.uri == *uri).then_some(location.range))
      .collect::<Option<Vec<lsp_types::Range>>>()?;

    (!ranges.is_empty()).then_some(lsp_types::LinkedEditingRanges {
      ranges,
      word_pattern: None,
    })
  }

  fn load(
    &self,
    language: &Language,
    uri: &lsp_types::Url,
  ) -> Option<Document> {
    let path = uri.to_path()?;

    let extension = Self::extension(&path)?;

    if !self.extensions.contains(extension)
      || !(self.imported(uri) || self.walked(&path))
    {
      return None;
    }

    Self::read(language, &path)
  }

  fn load_imports(
    &mut self,
    language: &Language,
    uri: &lsp_types::Url,
  ) -> BTreeSet<FileId> {
    let Some(file) = self.project.id(uri) else {
      return BTreeSet::new();
    };

    let missing = self
      .project
      .imports(file)
      .filter(|target| self.project.id(target).is_none())
      .cloned()
      .collect::<Vec<lsp_types::Url>>();

    let mut dirty = BTreeSet::new();

    for target in missing {
      if let Some(document) = self.load(language, &target) {
        dirty.extend(self.project.insert(language, target, document).1);
      }
    }

    dirty
  }

  fn moved(
    renames: &[(lsp_types::Url, lsp_types::Url)],
    uri: &lsp_types::Url,
  ) -> lsp_types::Url {
    for (old, new) in renames {
      if uri == old {
        return new.clone();
      }

      let prefix = format!("{}/", old.as_str().trim_end_matches('/'));

      if let Some(rest) = uri.as_str().strip_prefix(&prefix)
        && let Ok(moved) =
          format!("{}/{rest}", new.as_str().trim_end_matches('/'))
            .parse::<lsp_types::Url>()
      {
        return moved;
      }
    }

    uri.clone()
  }

  fn name(&self, target: &lsp_types::Location) -> Option<String> {
    Some(self.document(&target.uri)?.text_in(target.range))
  }

  pub(crate) fn new(language: &Language) -> Self {
    Self {
      extensions: BTreeSet::new(),
      folders: Vec::new(),
      open: BTreeMap::new(),
      project: Project::new(language, |uri, path| uri.join(path).ok()),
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

    let exports = self.exports();

    let Some(target) = self
      .entry(uri)
      .and_then(|entry| entry.document.location(position, uri, exports))
    else {
      return Vec::new();
    };

    let name = self.name(&target);

    include_definition
      .then(|| target.clone())
      .into_iter()
      .chain(self.documents().flat_map(|(uri, document)| {
        document.references(&target, name.as_deref(), uri, exports)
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

    self.open.insert(
      uri.clone(),
      Open {
        diagnostics: Vec::new(),
        version,
      },
    );

    let (_, dirty) =
      self
        .project
        .insert(language, uri.clone(), Document::new(language, text));

    let dirty = if self.scan(language, uri) {
      self.project.iter().map(|(file, _, _)| file).collect()
    } else {
      dirty
    };

    self.settle(language, hooks, uri, &dirty)
  }

  pub(crate) fn outgoing_calls(
    &self,
    language: &Language,
    item: &lsp_types::CallHierarchyItem,
  ) -> Vec<lsp_types::CallHierarchyOutgoingCall> {
    let uri = Self::normalize(&item.uri);

    let Some(document) = self.document(&uri) else {
      return Vec::new();
    };

    let Some(definition) = document.definition_of(item.selection_range) else {
      return Vec::new();
    };

    let mut calls = Vec::<(lsp_types::Location, Vec<lsp_types::Range>)>::new();

    for (target, range) in
      document.outgoing_calls(definition, &uri, self.exports())
    {
      match calls.iter_mut().find(|(location, _)| *location == target) {
        Some((_, ranges)) => ranges.push(range),
        None => calls.push((target, vec![range])),
      }
    }

    calls
      .into_iter()
      .filter_map(|(target, from_ranges)| {
        Some(lsp_types::CallHierarchyOutgoingCall {
          from_ranges,
          to: self.call_item(language, &target)?,
        })
      })
      .collect()
  }

  pub(crate) fn prepare_call_hierarchy(
    &self,
    language: &Language,
    uri: &lsp_types::Url,
    position: lsp_types::Position,
  ) -> Option<Vec<lsp_types::CallHierarchyItem>> {
    let symbol = self.symbol(&Self::normalize(uri), position)?;

    Some(vec![self.call_item(language, &symbol.location)?])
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
    let exports = Exports::new(&self.project);

    for uri in uris {
      let (Some(open), Some(document)) = (
        self.open.get_mut(uri),
        self.project.id(uri).and_then(|file| self.project.get(file)),
      ) else {
        continue;
      };

      open.diagnostics = document.diagnostics(language, hooks, uri, exports);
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

      if !self.open.contains_key(&uri) {
        self.sync(language, &uri);
      }
    }

    let uris = self.open.keys().cloned().collect::<Vec<lsp_types::Url>>();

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

    let embedded = self.entry(uri).and_then(|entry| {
      entry.document.embedded_rename(language, position, name)
    });

    if let Some(edits) = embedded {
      return edits.map(|edits| {
        Some(lsp_types::WorkspaceEdit::new(HashMap::from([(
          uri.clone(),
          edits,
        )])))
      });
    }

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
      let Some(document) = self.document(uri) else {
        continue;
      };

      if let Some(message) = document.rename_conflict(language, edits) {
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
          && !self.open.contains_key(&uri)
          && let Some(document) = Self::read(language, path)
        {
          self.project.insert(language, uri, document);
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
    dirty: &BTreeSet<FileId>,
  ) -> Vec<lsp_types::Url> {
    let loaded = self.load_imports(language, uri);

    let file = self.project.id(uri);

    let labelled = self
      .open
      .iter()
      .filter(|(_, open)| {
        open
          .diagnostics
          .iter()
          .flat_map(|diagnostic| &diagnostic.labels)
          .any(|label| file.is_some() && label.file == file)
      })
      .map(|(other, _)| other);

    let others = dirty
      .iter()
      .chain(&loaded)
      .filter_map(|file| self.project.path(*file))
      .chain(labelled)
      .filter(|other| *other != uri && self.open.contains_key(*other))
      .cloned()
      .collect::<BTreeSet<lsp_types::Url>>();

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
    self
      .entry(uri)?
      .document
      .symbol(position, uri, self.exports())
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

  fn sync(
    &mut self,
    language: &Language,
    uri: &lsp_types::Url,
  ) -> BTreeSet<FileId> {
    if let Some(document) = self.load(language, uri) {
      return self.project.insert(language, uri.clone(), document).1;
    }

    self
      .project
      .id(uri)
      .and_then(|file| self.project.remove(file))
      .map_or_default(|(_, dirty)| dirty)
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

  pub(crate) fn will_rename_files(
    &self,
    renames: &[lsp_types::FileRename],
  ) -> lsp_types::WorkspaceEdit {
    let renames = renames
      .iter()
      .filter_map(|rename| {
        Some((
          Self::normalize(&rename.old_uri.parse().ok()?),
          Self::normalize(&rename.new_uri.parse().ok()?),
        ))
      })
      .collect::<Vec<(lsp_types::Url, lsp_types::Url)>>();

    let changes = self
      .documents()
      .filter_map(|(uri, document)| {
        let source = Self::moved(&renames, uri);

        let edits = document
          .index()
          .imports
          .iter()
          .filter_map(|import| {
            let target = uri.join(&import.path).ok()?;

            let moved = Self::moved(&renames, &target);

            if source == *uri && moved == target {
              return None;
            }

            let path = source.make_relative(&moved)?;

            (path != import.path).then(|| {
              lsp_types::TextEdit::new(
                document.lsp_range(import.content()),
                path,
              )
            })
          })
          .collect::<Vec<lsp_types::TextEdit>>();

        (!edits.is_empty()).then(|| (uri.clone(), edits))
      })
      .collect::<HashMap<lsp_types::Url, Vec<lsp_types::TextEdit>>>();

    lsp_types::WorkspaceEdit::new(changes)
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
  fn moving_preserves_resolution(tc: hegel::TestCase) {
    const FILES: [&str; 3] = ["a", "b", "c"];

    const NAMES: [&str; 3] = ["d", "e", "f"];

    static LANGUAGE: LazyLock<Language> = LazyLock::new(|| {
      r#"
        grammar foo;
        kind bar: hoisted @export;
        token name = /[a-z]+/;
        token path = /"[^"]*"/;
        trivia space = /\s+/;
        Items = (Import | Def | Use)*;
        Import = 'import' path @import;
        Def = 'def' name @def(bar) ('=' name @ref(bar))?;
        Use = 'use' name @ref(bar);
      "#
      .parse()
      .unwrap()
    });

    fn resolutions(workspace: &Workspace) -> BTreeMap<(String, bool), usize> {
      let mut resolutions = BTreeMap::new();

      for (file, _, document) in workspace.project.iter() {
        for reference in &document.index().references {
          let resolved = reference.resolved.is_some()
            || workspace.project.resolve(file, reference).is_some();

          *resolutions
            .entry((reference.name.clone(), resolved))
            .or_default() += 1;
        }
      }

      resolutions
    }

    fn uri(name: &str) -> lsp_types::Url {
      format!("file:///{name}.foo").parse().unwrap()
    }

    let language = &*LANGUAGE;

    let index = |max| tc.draw(generators::integers::<usize>().max_value(max));

    let count = index(1) + 2;

    let mut texts = BTreeMap::new();

    for file in &FILES[..count] {
      let mut items = Vec::new();

      for _ in 0..index(4) {
        let name = NAMES[index(2)];

        items.push(match index(3) {
          0 => format!("import \"{}.foo\"", FILES[index(2)]),
          1 => format!("def {name}"),
          2 => format!("def {name} = {}", NAMES[index(2)]),
          _ => format!("use {name}"),
        });
      }

      texts.insert(uri(file), items.join("\n"));
    }

    let mut workspace = Workspace::new(language);

    for (uri, text) in &texts {
      workspace.open(language, &(), uri, text, 1);
    }

    let source = uri(FILES[index(count - 1)]);

    let target = uri(FILES[index(2)]);

    let file = workspace.project.id(&source).unwrap();

    let definitions = workspace
      .project
      .get(file)
      .unwrap()
      .index()
      .definitions
      .len();

    tc.assume(definitions > 0 && source != target);

    let Some(edits) = relocate(
      language,
      &workspace.project,
      file,
      index(definitions - 1),
      target,
      lsp_types::Url::make_relative,
    ) else {
      return;
    };

    let mut moved = texts.clone();

    for (uri, edits) in edits {
      let text = moved.entry(uri).or_default();

      for edit in edits.iter().rev() {
        edit.apply(text);
      }
    }

    let mut relocated = Workspace::new(language);

    for (uri, text) in &moved {
      relocated.open(language, &(), uri, text, 1);
    }

    assert_eq!(
      resolutions(&relocated),
      resolutions(&workspace),
      "{moved:#?}"
    );
  }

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
