use super::*;

#[derive(Clone, Debug)]
pub struct Project<P, T> {
  exports: FxHashMap<String, Vec<(FileId, usize)>>,
  files: Vec<Option<File<P, T>>>,
  ids: BTreeMap<P, FileId>,
  importers: Option<BTreeMap<P, BTreeSet<FileId>>>,
  join: fn(&P, &str) -> Option<P>,
}

impl<P: Clone + Ord, T: AsRef<Index>> Project<P, T> {
  fn attach(&mut self, language: &Language, file: FileId, path: P, unit: T) {
    let index = unit.as_ref();

    let exports = index
      .exports(language)
      .map(|definition| (definition.name.clone(), definition.kind))
      .collect::<BTreeSet<(String, usize)>>();

    let imports = index
      .imports
      .iter()
      .filter_map(|import| (self.join)(&path, &import.path))
      .collect::<BTreeSet<P>>();

    for (definition, data) in index.definitions.iter().enumerate() {
      if !data.exported(language) {
        continue;
      }

      let files = &self.files;

      let entries = self.exports.entry(data.name.clone()).or_default();

      let position = entries.partition_point(|(other, _)| {
        *other == file
          || files[other.index()]
            .as_ref()
            .is_some_and(|other| other.path <= path)
      });

      entries.insert(position, (file, definition));
    }

    if let Some(importers) = &mut self.importers {
      for import in &imports {
        importers.entry(import.clone()).or_default().insert(file);
      }
    }

    self.ids.insert(path.clone(), file);

    self.files[file.index()] = Some(File {
      exports,
      imports,
      path,
      unit,
    });
  }

  fn dependents(&self, path: &P, changed: bool) -> BTreeSet<FileId> {
    if !changed {
      return BTreeSet::new();
    }

    match &self.importers {
      Some(importers) => importers.get(path).cloned().unwrap_or_default(),
      None => self.ids.values().copied().collect(),
    }
  }

  fn detach(&mut self, file: FileId) -> Option<File<P, T>> {
    let detached = self.files.get_mut(file.index())?.take()?;

    for (name, _) in &detached.exports {
      let Some(entries) = self.exports.get_mut(name) else {
        continue;
      };

      entries.retain(|(other, _)| *other != file);

      if entries.is_empty() {
        self.exports.remove(name);
      }
    }

    if let Some(importers) = &mut self.importers {
      for import in &detached.imports {
        let Some(files) = importers.get_mut(import) else {
          continue;
        };

        files.remove(&file);

        if files.is_empty() {
          importers.remove(import);
        }
      }
    }

    Some(detached)
  }

  fn file(&self, file: FileId) -> Option<&File<P, T>> {
    self.files.get(file.index())?.as_ref()
  }

  #[must_use]
  pub fn get(&self, file: FileId) -> Option<&T> {
    Some(&self.file(file)?.unit)
  }

  #[must_use]
  pub fn id(&self, path: &P) -> Option<FileId> {
    self.ids.get(path).copied()
  }

  pub fn insert(
    &mut self,
    language: &Language,
    path: P,
    unit: T,
  ) -> (FileId, BTreeSet<FileId>) {
    let (file, before) = if let Some(file) = self.id(&path) {
      (
        file,
        self
          .detach(file)
          .map_or_else(BTreeSet::new, |file| file.exports),
      )
    } else {
      self.files.push(None);
      (FileId::new(self.files.len() - 1), BTreeSet::new())
    };

    self.attach(language, file, path, unit);

    (file, self.settle(file, &before))
  }

  pub fn iter(&self) -> impl Iterator<Item = (FileId, &P, &T)> {
    self
      .ids
      .iter()
      .filter_map(|(path, file)| Some((*file, path, self.get(*file)?)))
  }

  #[must_use]
  pub fn new(language: &Language, join: fn(&P, &str) -> Option<P>) -> Self {
    Self {
      exports: FxHashMap::default(),
      files: Vec::new(),
      ids: BTreeMap::new(),
      importers: language.imports.then(BTreeMap::new),
      join,
    }
  }

  #[must_use]
  pub fn path(&self, file: FileId) -> Option<&P> {
    Some(&self.file(file)?.path)
  }

  pub fn remove(&mut self, file: FileId) -> Option<(T, BTreeSet<FileId>)> {
    let removed = self.detach(file)?;

    self.ids.remove(&removed.path);

    let dirty = self.dependents(&removed.path, !removed.exports.is_empty());

    Some((removed.unit, dirty))
  }

  #[must_use]
  pub fn resolve(
    &self,
    file: FileId,
    reference: &Reference,
  ) -> Option<(FileId, usize)> {
    if reference.lookup != Lookup::Lexical {
      return None;
    }

    let source = self.file(file)?;

    self.exports.get(&reference.name)?.iter().copied().find(
      |(other, definition)| {
        let Some(target) = self.file(*other) else {
          return false;
        };

        *other != file
          && reference
            .kinds
            .contains(&target.unit.as_ref().definitions[*definition].kind)
          && (self.importers.is_none() || source.imports.contains(&target.path))
      },
    )
  }

  fn settle(
    &self,
    file: FileId,
    before: &BTreeSet<(String, usize)>,
  ) -> BTreeSet<FileId> {
    let Some(attached) = self.file(file) else {
      return BTreeSet::new();
    };

    let mut dirty =
      self.dependents(&attached.path, attached.exports != *before);

    dirty.insert(file);

    dirty
  }

  pub fn update(
    &mut self,
    language: &Language,
    file: FileId,
    f: impl FnOnce(&mut T),
  ) -> BTreeSet<FileId> {
    let Some(File {
      exports,
      path,
      mut unit,
      ..
    }) = self.detach(file)
    else {
      return BTreeSet::new();
    };

    f(&mut unit);

    self.attach(language, file, path, unit);

    self.settle(file, &exports)
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  struct Unit(Index);

  impl AsRef<Index> for Unit {
    fn as_ref(&self) -> &Index {
      &self.0
    }
  }

  const EXPORTS: &str = r"
    grammar foo;
    kind bar: hoisted @export;
    token name = /[a-z]+/;
    trivia space = /\s+/;
    Items = (Def | Use)*;
    Def = 'def' name @def(bar);
    Use = 'use' name @ref(bar);
  ";

  const IMPORTS: &str = r"
    grammar foo;
    kind bar: hoisted @export;
    token name = /[a-z]+/;
    trivia space = /\s+/;
    Items = (Def | Use | Import)*;
    Def = 'def' name @def(bar);
    Use = 'use' name @ref(bar);
    Import = 'import' name @import;
  ";

  fn project(
    grammar: &str,
    files: &[(&str, &str)],
  ) -> (Language, Project<String, Unit>) {
    let language = grammar.parse::<Language>().unwrap();

    let mut project = Project::new(&language, |_, path| Some(path.into()));

    for (path, text) in files {
      project.insert(&language, (*path).into(), unit(&language, text));
    }

    (language, project)
  }

  fn paths(
    project: &Project<String, Unit>,
    files: &BTreeSet<FileId>,
  ) -> Vec<String> {
    files
      .iter()
      .map(|file| project.path(*file).unwrap().clone())
      .collect()
  }

  fn unit(language: &Language, text: &str) -> Unit {
    Unit(Index::new(language, &language.parse(text)))
  }

  #[test]
  fn dirty() {
    #[track_caller]
    fn case(grammar: &str, text: &str, expected: &[&str]) {
      let (language, mut project) = project(
        grammar,
        &[
          ("a", "def foo"),
          ("b", "import a use foo"),
          ("c", "use foo"),
        ],
      );

      let a = project.id(&"a".into()).unwrap();

      let dirty = project.update(&language, a, |a| *a = unit(&language, text));

      assert_eq!(paths(&project, &dirty), expected);
    }

    case(EXPORTS, "def foo use foo", &["a"]);
    case(EXPORTS, "def bar", &["a", "b", "c"]);
    case(IMPORTS, "def foo use foo", &["a"]);
    case(IMPORTS, "def bar", &["a", "b"]);
  }

  #[test]
  fn remove() {
    let (_, mut project) =
      project(IMPORTS, &[("a", "def foo"), ("b", "import a use foo")]);

    let a = project.id(&"a".into()).unwrap();

    let (_, dirty) = project.remove(a).unwrap();

    assert_eq!(paths(&project, &dirty), ["b"]);

    assert_eq!(project.id(&"a".into()), None);

    let b = project.id(&"b".into()).unwrap();

    assert_eq!(
      project.resolve(b, &project.get(b).unwrap().0.references[0]),
      None,
    );
  }

  #[test]
  fn resolve() {
    #[track_caller]
    fn case(grammar: &str, text: &str, expected: Option<(&str, usize)>) {
      let (_, project) =
        project(grammar, &[("a", "def bar def foo"), ("b", text)]);

      let b = project.id(&"b".into()).unwrap();

      let reference = project.get(b).unwrap().0.references.last().unwrap();

      assert_eq!(
        project.resolve(b, reference).map(|(file, definition)| {
          (project.path(file).unwrap().as_str(), definition)
        }),
        expected,
      );
    }

    case(EXPORTS, "use foo", Some(("a", 1)));
    case(IMPORTS, "use foo", None);
    case(IMPORTS, "import a use foo", Some(("a", 1)));
    case(IMPORTS, "import c use foo", None);
  }
}
