use super::*;

const CODES: [&str; 3] =
  ["ambiguous_name", "undefined_member", "unresolved_import"];

type Drafts<P> = BTreeMap<P, (Vec<Edit>, Draft)>;

#[derive(Clone)]
struct Draft {
  index: Index,
  parse: Parse,
}

impl AsRef<Index> for Draft {
  fn as_ref(&self) -> &Index {
    &self.index
  }
}

impl AsRef<Parse> for Draft {
  fn as_ref(&self) -> &Parse {
    &self.parse
  }
}

struct Plan<P> {
  additions: BTreeMap<P, BTreeSet<P>>,
  removals: BTreeMap<P, BTreeSet<usize>>,
}

struct Relocation<'a, P, T> {
  definition: usize,
  item: SyntaxNode,
  language: &'a Language,
  project: &'a Project<P, T>,
  relative: fn(&P, &P) -> Option<String>,
  separator: String,
  source: FileId,
  source_path: P,
  target: P,
  template: Option<(String, Range<usize>)>,
}

pub fn relocate<P: Clone + Ord, T: AsRef<Index> + AsRef<Parse>>(
  language: &Language,
  project: &Project<P, T>,
  source: FileId,
  definition: usize,
  target: P,
  relative: fn(&P, &P) -> Option<String>,
) -> Option<Vec<(P, Vec<Edit>)>> {
  let relocation =
    Relocation::new(language, project, source, definition, target, relative)?;

  let plan = Plan {
    additions: relocation.additions()?,
    removals: BTreeMap::new(),
  };

  let drafts = relocation.draft(&plan)?;

  let removals = relocation.removals(&drafts)?;

  let drafts = if removals.is_empty() {
    drafts
  } else {
    relocation.draft(&Plan { removals, ..plan })?
  };

  relocation.validate(&drafts)?;

  Some(
    drafts
      .into_iter()
      .filter(|(_, (edits, _))| !edits.is_empty())
      .map(|(path, (edits, _))| (path, edits))
      .collect(),
  )
}

impl<'a, P: Clone + Ord, T: AsRef<Index> + AsRef<Parse>> Relocation<'a, P, T> {
  fn additions(&self) -> Option<BTreeMap<P, BTreeSet<P>>> {
    if !self.language.imports {
      return Some(BTreeMap::new());
    }

    let index = Self::index(self.project.get(self.source)?);

    let range = self.range();

    let mut additions = BTreeMap::<P, BTreeSet<P>>::new();

    for reference in &index.references {
      if !range.contains(&reference.range.start) {
        continue;
      }

      let dependency = match reference.resolved {
        Some(definition) => (!range
          .contains(&index.definitions[definition].range.start))
        .then(|| self.source_path.clone()),
        None => self
          .project
          .resolve(self.source, reference)
          .and_then(|(file, _)| self.project.path(file).cloned()),
      };

      if let Some(dependency) = dependency {
        additions
          .entry(self.target.clone())
          .or_default()
          .insert(dependency);
      }
    }

    for (file, path, unit) in self.project.iter() {
      if self.refers(file, Self::index(unit)) {
        additions
          .entry(path.clone())
          .or_default()
          .insert(self.target.clone());
      }
    }

    for (importer, imported) in &mut additions {
      imported.remove(importer);

      if let Some(file) = self.project.id(importer) {
        imported.retain(|path| {
          !self.project.imports(file).any(|import| import == path)
        });
      }
    }

    additions.retain(|_, imported| !imported.is_empty());

    Some(additions)
  }

  fn codes(diagnostics: &[Diagnostic]) -> [usize; CODES.len()] {
    CODES.map(|code| {
      diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == Some(code))
        .count()
    })
  }

  fn draft(&self, plan: &Plan<P>) -> Option<Drafts<P>> {
    let mut paths = plan.additions.keys().cloned().collect::<BTreeSet<P>>();

    paths.extend(plan.removals.keys().cloned());

    paths.insert(self.source_path.clone());

    paths.insert(self.target.clone());

    let mut drafts = BTreeMap::new();

    for path in paths {
      let unit = self
        .project
        .id(&path)
        .and_then(|file| self.project.get(file));

      let (text, errors) = unit.map_or((String::new(), 0), |unit| {
        let parse = Self::parse(unit);
        (parse.syntax().to_string(), parse.errors.len())
      });

      let edits = self.edits(plan, &path)?;

      let mut text = text;

      for edit in edits.iter().rev() {
        edit.apply(&mut text);
      }

      let parse = self.language.parse(&text);

      if parse.errors.len() > errors {
        return None;
      }

      let index = Index::new(self.language, &parse);

      drafts.insert(path, (edits, Draft { index, parse }));
    }

    Some(drafts)
  }

  fn edits(&self, plan: &Plan<P>, path: &P) -> Option<Vec<Edit>> {
    let separator = &self.separator;

    let imports = plan
      .additions
      .get(path)
      .into_iter()
      .flatten()
      .map(|imported| self.import(path, imported))
      .collect::<Option<Vec<String>>>()?;

    let item = (*path == self.target).then(|| self.item.to_string());

    let unit = self
      .project
      .id(path)
      .and_then(|file| self.project.get(file));

    let root = unit.map(|unit| Self::parse(unit).syntax());

    let end = root
      .as_ref()
      .map_or(0, |root| usize::from(root.text_range().end()));

    let Some((unit, root)) = unit
      .zip(root)
      .filter(|(_, root)| root.first_child().is_some())
    else {
      let text = imports.into_iter().chain(item).collect::<Vec<String>>();

      return Some(vec![Edit {
        range: end..end,
        text: format!("{}\n", text.join(separator)),
      }]);
    };

    let index = Self::index(unit);

    let parse = Self::parse(unit);

    let mut editor = SyntaxEditor::new(root.clone());

    if !imports.is_empty() {
      let removed = plan.removals.get(path);

      match index
        .imports
        .iter()
        .enumerate()
        .filter(|(import, _)| {
          removed.is_none_or(|removed| !removed.contains(import))
        })
        .filter_map(|(_, import)| import.node(parse))
        .next_back()
      {
        Some(last) => editor.insert_after(
          last,
          format!("{separator}{}", imports.join(separator)),
        ),
        None => editor.insert_before(
          root.first_child()?,
          format!("{}{separator}", imports.join(separator)),
        ),
      }
    }

    if let Some(item) = item {
      editor.insert_after(root.last_child()?, format!("{separator}{item}"));
    }

    if *path == self.source_path {
      editor.delete(self.item.clone());
    }

    for import in plan.removals.get(path).into_iter().flatten() {
      editor.delete(index.imports[*import].node(parse)?);
    }

    editor.finish(self.language)
  }

  fn identity<U: AsRef<Index>>(
    project: &Project<P, U>,
    file: FileId,
    reference: &Reference,
  ) -> Option<(P, usize)> {
    let (file, definition) = match reference.resolved {
      Some(definition) => (file, definition),
      None => project.resolve(file, reference)?,
    };

    Some((
      project.path(file)?.clone(),
      project.get(file)?.as_ref().definitions[definition]
        .range
        .start,
    ))
  }

  fn import(&self, from: &P, to: &P) -> Option<String> {
    let path = (self.relative)(from, to)?;

    let (text, content) = self.template.as_ref()?;

    Some(format!(
      "{}{path}{}",
      &text[..content.start],
      &text[content.end..],
    ))
  }

  fn index(unit: &T) -> &Index {
    unit.as_ref()
  }

  fn new(
    language: &'a Language,
    project: &'a Project<P, T>,
    source: FileId,
    definition: usize,
    target: P,
    relative: fn(&P, &P) -> Option<String>,
  ) -> Option<Self> {
    let source_path = project.path(source)?.clone();

    if source_path == target {
      return None;
    }

    let unit = project.get(source)?;

    let index = Self::index(unit);

    let parse = Self::parse(unit);

    let data = index.definitions.get(definition)?;

    if data.scope != 0 {
      return None;
    }

    let others = index
      .definitions
      .iter()
      .enumerate()
      .filter(|(other, data)| *other != definition && data.scope == 0)
      .map(|(_, data)| data.range.start)
      .chain(index.imports.iter().map(|import| import.range.start))
      .collect::<Vec<usize>>();

    let root = parse.syntax();

    let tokens = root
      .descendants_with_tokens()
      .filter_map(NodeOrToken::into_token)
      .filter(|token| !language.trivia(token.kind()))
      .map(|token| Range::<usize>::from(token.text_range()))
      .collect::<Vec<Range<usize>>>();

    let file = tokens.first()?.start..tokens.last()?.end;

    let boundary = |node: &SyntaxNode| {
      let range = Range::<usize>::from(node.text_range());

      (range.start <= file.start && file.end <= range.end)
        || others.iter().any(|other| range.contains(other))
    };

    let item = root
      .covering_element(Indexer::text_range(&data.range)?)
      .parent()?
      .ancestors()
      .find(|node| node.parent().is_none_or(|parent| boundary(&parent)))?;

    let separator = match item.prev_sibling_or_token() {
      Some(NodeOrToken::Token(token))
        if language.trivia(token.kind())
          && token.text().chars().all(char::is_whitespace) =>
      {
        token.text().to_owned()
      }
      _ => "\n".into(),
    };

    let template = if language.imports {
      project
        .iter()
        .find_map(|(_, _, unit)| {
          let parse = Self::parse(unit);

          Self::index(unit).imports.first()?.template(
            language,
            parse,
            &parse.syntax().to_string(),
          )
        })
        .or_else(|| Import::sampled(language))
    } else {
      None
    };

    Some(Self {
      definition,
      item,
      language,
      project,
      relative,
      separator,
      source,
      source_path,
      target,
      template,
    })
  }

  fn parse(unit: &T) -> &Parse {
    unit.as_ref()
  }

  fn placed(edits: &[Edit], item: &str) -> Option<usize> {
    let mut added = 0;

    let mut removed = 0;

    for edit in edits {
      if let Some(offset) = edit.text.find(item) {
        return (edit.range.start + added + offset).checked_sub(removed);
      }

      added += edit.text.len();

      removed += edit.range.len();
    }

    None
  }

  fn range(&self) -> Range<usize> {
    self.item.text_range().into()
  }

  fn refers(&self, file: FileId, index: &Index) -> bool {
    let range = self.range();

    index.references.iter().any(|reference| {
      if file == self.source {
        return reference.resolved == Some(self.definition)
          && !range.contains(&reference.range.start);
      }

      reference.resolved.is_none()
        && self.project.resolve(file, reference)
          == Some((self.source, self.definition))
    })
  }

  fn removals(
    &self,
    drafts: &Drafts<P>,
  ) -> Option<BTreeMap<P, BTreeSet<usize>>> {
    let after = self.scratch(drafts);

    let origin = after.id(&self.source_path)?;

    let mut removals = BTreeMap::new();

    for (file, path, unit) in self.project.iter() {
      if file == self.source
        || !self
          .project
          .imports(file)
          .any(|import| *import == self.source_path)
      {
        continue;
      }

      let moved = after.id(path)?;

      let used = after.get(moved)?.index.references.iter().any(|reference| {
        reference.resolved.is_none()
          && after
            .resolve(moved, reference)
            .is_some_and(|(file, _)| file == origin)
      });

      if used {
        continue;
      }

      let parse = Self::parse(unit);

      let imports = Self::index(unit)
        .imports
        .iter()
        .enumerate()
        .filter(|(_, import)| {
          self.project.join(path, &import.path).as_ref()
            == Some(&self.source_path)
            && import.node(parse).is_some()
        })
        .map(|(index, _)| index)
        .collect::<BTreeSet<usize>>();

      if !imports.is_empty() {
        removals.insert(path.clone(), imports);
      }
    }

    Some(removals)
  }

  fn scratch(&self, drafts: &Drafts<P>) -> Project<P, Draft> {
    let unchanged = self
      .project
      .iter()
      .filter(|(_, path, _)| !drafts.contains_key(*path))
      .map(|(_, path, unit)| {
        (
          path.clone(),
          Draft {
            index: Self::index(unit).clone(),
            parse: Self::parse(unit).clone(),
          },
        )
      })
      .collect::<Vec<(P, Draft)>>();

    let changed = drafts
      .iter()
      .map(|(path, (_, draft))| (path.clone(), draft.clone()));

    self
      .project
      .rebuild(self.language, unchanged.into_iter().chain(changed))
  }

  fn validate(&self, drafts: &Drafts<P>) -> Option<()> {
    let after = self.scratch(drafts);

    let range = self.range();

    let item = self.item.to_string();

    let (edits, _) = drafts.get(&self.target)?;

    let start = Self::placed(edits, &item)?;

    let map = |path: &P, offset: usize| {
      if *path == self.source_path && range.contains(&offset) {
        return Some((self.target.clone(), start + offset - range.start));
      }

      match drafts.get(path) {
        Some((edits, _)) => {
          Some((path.clone(), Semantics::shift(edits, offset)?))
        }
        None => Some((path.clone(), offset)),
      }
    };

    for (file, path, unit) in self.project.iter() {
      for reference in &Self::index(unit).references {
        let expected = match Self::identity(self.project, file, reference) {
          Some((path, offset)) => Some(map(&path, offset)?),
          None => None,
        };

        let (moved, offset) = map(path, reference.range.start)?;

        let moved = after.id(&moved)?;

        let index = &after.get(moved)?.index;

        let reference =
          &index.references[index.reference_starting_at(offset)?];

        if Self::identity(&after, moved, reference) != expected {
          return None;
        }
      }
    }

    let target = after.id(&self.target)?;

    let index = &after.get(target)?.index;

    let moved = start
      + Self::index(self.project.get(self.source)?).definitions
        [self.definition]
        .range
        .start
      - range.start;

    let definition = index
      .definitions
      .iter()
      .position(|definition| definition.range.start == moved)?;

    if index.duplicated(definition) {
      return None;
    }

    for (path, (_, draft)) in drafts {
      let before = self.project.id(path).map_or([0; CODES.len()], |file| {
        self.project.get(file).map_or([0; CODES.len()], |unit| {
          Self::codes(&self.project.diagnostics(
            self.language,
            file,
            Self::parse(unit),
          ))
        })
      });

      let after = Self::codes(&after.diagnostics(
        self.language,
        after.id(path)?,
        &draft.parse,
      ));

      if after
        .iter()
        .zip(before)
        .any(|(after, before)| *after > before)
      {
        return None;
      }
    }

    Some(())
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  const GRAMMAR: &str = r#"
    grammar foo;
    kind bar: hoisted @export;
    token name = /[a-z]+/;
    token path = /"[^"]*"/;
    trivia space = /\s+/;
    Items = Item*;
    Item @inline = Import | Def | Mod | Use;
    Import = 'import' path @import;
    Def = 'def' name @def(bar) ('=' name @ref(bar))?;
    Mod @scope = 'mod' name @def(bar, members) '{' Item* '}';
    Use = 'use' name @ref(bar) ('.' name @ref(bar, member))*;
  "#;

  #[test]
  fn relocate() {
    #[track_caller]
    fn case(
      grammar: &str,
      files: &[(&str, &str)],
      source: &str,
      name: &str,
      target: &str,
      expected: Option<&[(&str, &str)]>,
    ) {
      let language = grammar.parse::<Language>().unwrap();

      let mut project =
        Project::new(&language, |_, path: &str| Some(path.to_owned()));

      for (path, text) in files {
        let parse = language.parse(text);

        let index = Index::new(&language, &parse);

        project.insert(&language, (*path).to_owned(), Draft { index, parse });
      }

      let file = project.id(&source.to_owned()).unwrap();

      let definition = project
        .get(file)
        .unwrap()
        .index
        .definitions
        .iter()
        .position(|definition| definition.name == name)
        .unwrap();

      let actual = super::relocate(
        &language,
        &project,
        file,
        definition,
        target.to_owned(),
        |_, to| Some(to.clone()),
      )
      .map(|edits| {
        edits
          .into_iter()
          .map(|(path, edits)| {
            let mut text = project
              .id(&path)
              .and_then(|file| project.get(file))
              .map_or_else(String::new, |unit| unit.parse.syntax().to_string());

            for edit in edits.iter().rev() {
              edit.apply(&mut text);
            }

            (path, text)
          })
          .collect::<Vec<(String, String)>>()
      });

      assert_eq!(
        actual,
        expected.map(|expected| {
          expected
            .iter()
            .map(|(path, text)| ((*path).to_owned(), (*text).to_owned()))
            .collect()
        }),
      );
    }

    case(
      GRAMMAR,
      &[("a", "def baz\ndef qux"), ("b", "import \"a\"\nuse baz")],
      "a",
      "baz",
      "c",
      Some(&[
        ("a", "def qux"),
        ("b", "import \"c\"\nuse baz"),
        ("c", "def baz\n"),
      ]),
    );
    case(
      GRAMMAR,
      &[("a", "def baz = qux\ndef qux"), ("b", "def quux")],
      "a",
      "baz",
      "b",
      Some(&[
        ("a", "def qux"),
        ("b", "import \"a\"\ndef quux\ndef baz = qux"),
      ]),
    );
    case(
      GRAMMAR,
      &[("a", "def baz\nuse baz")],
      "a",
      "baz",
      "b",
      Some(&[("a", "import \"b\"\nuse baz"), ("b", "def baz\n")]),
    );
    case(
      GRAMMAR,
      &[("a", "def baz"), ("b", "def baz")],
      "a",
      "baz",
      "b",
      None,
    );
    case(
      GRAMMAR,
      &[("a", "def baz\ndef qux"), ("b", "import \"a\"\nuse baz")],
      "a",
      "baz",
      "b",
      Some(&[("a", "def qux"), ("b", "use baz\ndef baz")]),
    );
    case(
      &GRAMMAR.replace(" @import", ""),
      &[("a", "def baz\ndef qux"), ("b", "use baz")],
      "a",
      "baz",
      "b",
      Some(&[("a", "def qux"), ("b", "use baz\ndef baz")]),
    );
    case(
      GRAMMAR,
      &[
        ("a", "mod baz { def qux }"),
        ("b", "import \"a\"\nuse baz.qux"),
      ],
      "a",
      "baz",
      "c",
      Some(&[
        ("a", ""),
        ("b", "import \"c\"\nuse baz.qux"),
        ("c", "mod baz { def qux }\n"),
      ]),
    );
  }
}
