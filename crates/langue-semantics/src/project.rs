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

    let shapes = index.shapes(language);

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
      imports,
      path,
      shapes,
      unit,
    });
  }

  fn candidates<'a>(
    &'a self,
    file: FileId,
    reference: &'a Reference,
  ) -> impl Iterator<Item = (FileId, usize)> + 'a {
    let source = self.file(file);

    self
      .exports
      .get(&reference.name)
      .into_iter()
      .flatten()
      .copied()
      .filter(move |(other, definition)| {
        let (Some(source), Some(target)) = (source, self.file(*other)) else {
          return false;
        };

        *other != file
          && reference
            .kinds
            .contains(&target.unit.as_ref().definitions[*definition].kind)
          && (self.importers.is_none() || source.imports.contains(&target.path))
      })
  }

  fn definition(
    &self,
    file: FileId,
    reference: usize,
  ) -> Option<(FileId, usize)> {
    let reference = &self.get(file)?.as_ref().references[reference];

    match reference.resolved {
      Some(definition) => Some((file, definition)),
      None => self.resolve(file, reference),
    }
  }

  fn dependents(&self, path: &P, changed: bool) -> BTreeSet<FileId> {
    if !changed {
      return BTreeSet::new();
    }

    let Some(importers) = &self.importers else {
      return self.ids.values().copied().collect();
    };

    let mut dirty = BTreeSet::new();

    let mut pending = vec![path.clone()];

    while let Some(path) = pending.pop() {
      for file in importers.get(&path).into_iter().flatten() {
        if dirty.insert(*file)
          && let Some(file) = self.file(*file)
        {
          pending.push(file.path.clone());
        }
      }
    }

    dirty
  }

  fn detach(&mut self, file: FileId) -> Option<File<P, T>> {
    let detached = self.files.get_mut(file.index())?.take()?;

    for shape in &detached.shapes {
      let [name] = shape.path.as_slice() else {
        continue;
      };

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

  #[must_use]
  pub fn diagnostics(
    &self,
    language: &Language,
    file: FileId,
    parse: &Parse,
  ) -> Vec<Diagnostic> {
    let Some(source) = self.file(file) else {
      return Vec::new();
    };

    let index = source.unit.as_ref();

    let undefined = index
      .references
      .iter()
      .filter(|reference| {
        let Lookup::Member { qualifier } = reference.lookup else {
          return false;
        };

        !index.checked(reference)
          && self.members(file, qualifier).is_some()
          && self.resolve(file, reference).is_none()
      })
      .filter_map(|reference| index.undefined(language, reference));

    let candidates = index
      .references
      .iter()
      .filter(|reference| {
        self.importers.is_some()
          && reference.lookup == Lookup::Lexical
          && reference.resolved.is_none()
          && reference.builtin.is_none()
      })
      .map(|reference| {
        let mut candidates = self
          .candidates(file, reference)
          .collect::<Vec<(FileId, usize)>>();

        candidates.dedup_by_key(|(other, _)| *other);

        (reference, candidates)
      })
      .collect::<Vec<(&Reference, Vec<(FileId, usize)>)>>();

    let imports = index.imports.iter().map(|import| {
      let Some(target) =
        (self.join)(&source.path, &import.path).and_then(|path| self.id(&path))
      else {
        return Some(import.unresolved(parse));
      };

      let used = candidates.iter().any(|(_, candidates)| {
        candidates.iter().any(|(other, _)| *other == target)
      });

      (!used).then(|| import.unused(language, parse))
    });

    let ambiguous = candidates.iter().map(|(reference, candidates)| {
      let [(file, definition), _, ..] = candidates.as_slice() else {
        return None;
      };

      let kind = &language.kinds
        [self.get(*file)?.as_ref().definitions[*definition].kind]
        .name;

      let diagnostic = Diagnostic::warning(
        format!("ambiguous {kind} `{}`", reference.name),
        reference.range.clone(),
      )
      .code("ambiguous_name");

      Some(candidates.iter().fold(
        diagnostic,
        |diagnostic, (file, definition)| {
          let Some(unit) = self.get(*file) else {
            return diagnostic;
          };

          diagnostic.label_in(
            *file,
            "exported here",
            unit.as_ref().definitions[*definition].range.clone(),
          )
        },
      ))
    });

    let mut diagnostics = imports
      .chain(ambiguous)
      .flatten()
      .chain(undefined)
      .collect::<Vec<Diagnostic>>();

    diagnostics.sort_by_key(|diagnostic| diagnostic.range.start);

    diagnostics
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

  pub(crate) fn identity(
    &self,
    file: FileId,
    reference: &Reference,
  ) -> Option<(P, usize)> {
    let (file, definition) = match reference.resolved {
      Some(definition) => (file, definition),
      None => self.resolve(file, reference)?,
    };

    Some((
      self.path(file)?.clone(),
      self.get(file)?.as_ref().definitions[definition].range.start,
    ))
  }

  #[must_use]
  pub fn importable(&self, file: FileId, reference: &Reference) -> Vec<FileId> {
    let (Some(source), Some(_)) = (self.file(file), &self.importers) else {
      return Vec::new();
    };

    if reference.lookup != Lookup::Lexical {
      return Vec::new();
    }

    let mut files = self
      .exports
      .get(&reference.name)
      .into_iter()
      .flatten()
      .filter(|(other, definition)| {
        *other != file
          && self.file(*other).is_some_and(|target| {
            !source.imports.contains(&target.path)
              && reference
                .kinds
                .contains(&target.unit.as_ref().definitions[*definition].kind)
          })
      })
      .map(|(other, _)| *other)
      .collect::<Vec<FileId>>();

    files.dedup();

    files
  }

  pub fn imports(&self, file: FileId) -> impl Iterator<Item = &P> {
    self.file(file).into_iter().flat_map(|file| &file.imports)
  }

  pub fn insert(
    &mut self,
    language: &Language,
    path: P,
    unit: T,
  ) -> (FileId, BTreeSet<FileId>) {
    let (file, before) = if let Some(file) = self.id(&path) {
      (file, self.detach(file).map(|file| file.shapes))
    } else {
      self.files.push(None);
      (FileId::new(self.files.len() - 1), None)
    };

    self.attach(language, file, path, unit);

    (file, self.settle(file, before.as_ref()))
  }

  pub fn iter(&self) -> impl Iterator<Item = (FileId, &P, &T)> {
    self
      .ids
      .iter()
      .filter_map(|(path, file)| Some((*file, path, self.get(*file)?)))
  }

  pub(crate) fn join(&self, base: &P, path: &str) -> Option<P> {
    (self.join)(base, path)
  }

  fn members(&self, file: FileId, qualifier: usize) -> Option<(FileId, usize)> {
    let mut seen = FxHashSet::default();

    iter::successors(self.definition(file, qualifier), |(file, definition)| {
      let typed = self.get(*file)?.as_ref().definitions[*definition].typed?;
      self.definition(*file, typed)
    })
    .take_while(|definition| seen.insert(*definition))
    .find_map(|(file, definition)| {
      Some((
        file,
        self.get(file)?.as_ref().definitions[definition].members?,
      ))
    })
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

  pub(crate) fn rebuild<U: AsRef<Index>>(
    &self,
    language: &Language,
    units: impl IntoIterator<Item = (P, U)>,
  ) -> Project<P, U> {
    let mut project = Project::new(language, self.join);

    for (path, unit) in units {
      project.insert(language, path, unit);
    }

    project
  }

  pub fn remove(&mut self, file: FileId) -> Option<(T, BTreeSet<FileId>)> {
    let removed = self.detach(file)?;

    self.ids.remove(&removed.path);

    let dirty = self.dependents(
      &removed.path,
      self.importers.is_some() || !removed.shapes.is_empty(),
    );

    Some((removed.unit, dirty))
  }

  #[must_use]
  pub fn resolve(
    &self,
    file: FileId,
    reference: &Reference,
  ) -> Option<(FileId, usize)> {
    match reference.lookup {
      Lookup::Lexical => self.candidates(file, reference).next(),
      Lookup::Member { qualifier } => {
        let (target, scope) = self.members(file, qualifier)?;

        let index = self.get(target)?.as_ref();

        index.scopes[scope]
          .definitions
          .get(&reference.name)?
          .iter()
          .copied()
          .find(|definition| {
            reference
              .kinds
              .contains(&index.definitions[*definition].kind)
          })
          .map(|definition| (target, definition))
      }
      Lookup::Opaque => None,
    }
  }

  fn settle(
    &self,
    file: FileId,
    before: Option<&BTreeSet<Shape>>,
  ) -> BTreeSet<FileId> {
    let Some(attached) = self.file(file) else {
      return BTreeSet::new();
    };

    let changed = match before {
      Some(before) => attached.shapes != *before,
      None => self.importers.is_some() || !attached.shapes.is_empty(),
    };

    let mut dirty = self.dependents(&attached.path, changed);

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
      path,
      shapes,
      mut unit,
      ..
    }) = self.detach(file)
    else {
      return BTreeSet::new();
    };

    f(&mut unit);

    self.attach(language, file, path, unit);

    self.settle(file, Some(&shapes))
  }

  #[must_use]
  pub fn visible(&self, file: FileId) -> Vec<(FileId, usize)> {
    let Some(source) = self.file(file) else {
      return Vec::new();
    };

    let mut names = self.exports.keys().collect::<Vec<&String>>();

    names.sort();

    names
      .into_iter()
      .flat_map(|name| &self.exports[name])
      .copied()
      .filter(|(other, _)| {
        *other != file
          && self.file(*other).is_some_and(|target| {
            self.importers.is_none() || source.imports.contains(&target.path)
          })
      })
      .collect()
  }

  #[must_use]
  pub fn visible_members(
    &self,
    file: FileId,
    qualifier: usize,
  ) -> Vec<(FileId, usize)> {
    let Some((target, scope)) = self.members(file, qualifier) else {
      return Vec::new();
    };

    let Some(unit) = self.get(target) else {
      return Vec::new();
    };

    unit
      .as_ref()
      .definitions
      .iter()
      .enumerate()
      .filter(|(_, definition)| definition.scope == scope)
      .map(|(definition, _)| (target, definition))
      .collect()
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

  const MEMBERS: &str = r"
    grammar foo;
    kind bar: hoisted @export;
    kind baz: hoisted @export;
    token name = /[a-z]+/;
    trivia space = /\s+/;
    Items = Item*;
    Item @inline = Def | Let | Use;
    Def @scope = 'def' name @def(bar, members) '{' Item* '}';
    Let = 'let' name @def(baz) ':' Type @type;
    Type = name @ref(bar);
    Use = 'use' name @ref(bar | baz) ('.' name @ref(bar, member))*;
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
          ("d", "import b"),
        ],
      );

      let a = project.id(&"a".into()).unwrap();

      let dirty = project.update(&language, a, |a| *a = unit(&language, text));

      assert_eq!(paths(&project, &dirty), expected);
    }

    case(EXPORTS, "def foo use foo", &["a"]);
    case(EXPORTS, "def bar", &["a", "b", "c", "d"]);
    case(IMPORTS, "def foo use foo", &["a"]);
    case(IMPORTS, "def bar", &["a", "b", "d"]);
  }

  #[test]
  fn diagnostics() {
    #[track_caller]
    fn case(grammar: &str, text: &str, expected: &[Diagnostic]) {
      let (language, project) =
        project(grammar, &[("a", "def foo"), ("b", "def foo"), ("c", text)]);

      let c = project.id(&"c".into()).unwrap();

      assert_eq!(
        project.diagnostics(&language, c, &language.parse(text)),
        expected,
      );
    }

    case(EXPORTS, "use foo", &[]);
    case(IMPORTS, "import a use foo", &[]);
    case(
      IMPORTS,
      "import d",
      &[Diagnostic::new("unresolved import d", 7..8).code("unresolved_import")],
    );
    case(
      IMPORTS,
      "import a",
      &[Diagnostic::warning("unused import `a`", 7..8)
        .code("unused_import")
        .tag(Tag::Unnecessary)
        .fix(
          "Remove unused import `a`",
          vec![Edit {
            range: 0..8,
            text: String::new(),
          }],
        )],
    );
    case(
      IMPORTS,
      "import a import b use foo",
      &[Diagnostic::warning("ambiguous bar `foo`", 22..25)
        .code("ambiguous_name")
        .label_in(FileId::new(0), "exported here", 4..7)
        .label_in(FileId::new(1), "exported here", 4..7)],
    );
  }

  #[test]
  fn insert() {
    #[track_caller]
    fn case(grammar: &str, expected: &[&str]) {
      let (language, mut project) = project(grammar, &[("a", "import b")]);

      let (_, dirty) =
        project.insert(&language, "b".into(), unit(&language, ""));

      assert_eq!(paths(&project, &dirty), expected);
    }

    case(EXPORTS, &["b"]);
    case(IMPORTS, &["a", "b"]);
  }

  #[test]
  fn members() {
    #[track_caller]
    fn case(text: &str, expected: Option<(&str, usize)>) {
      let (_, project) = project(
        MEMBERS,
        &[
          ("a", "def foo { def bar { def baz { } } }"),
          ("b", "let qux: foo"),
          ("c", text),
        ],
      );

      let c = project.id(&"c".into()).unwrap();

      let reference = project.get(c).unwrap().0.references.last().unwrap();

      assert_eq!(
        project.resolve(c, reference).map(|(file, definition)| {
          (project.path(file).unwrap().as_str(), definition)
        }),
        expected,
      );
    }

    case("use foo.bar", Some(("a", 1)));
    case("use foo.bar.baz", Some(("a", 2)));
    case("use qux.bar", Some(("a", 1)));
    case("use foo.qux", None);
  }

  #[test]
  fn members_dirty() {
    let (language, mut project) = project(
      MEMBERS,
      &[("a", "def foo { def bar { } }"), ("b", "use foo.bar")],
    );

    let a = project.id(&"a".into()).unwrap();

    let dirty = project.update(&language, a, |a| {
      *a = unit(&language, "def foo { def baz { } }");
    });

    assert_eq!(paths(&project, &dirty), ["a", "b"]);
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
