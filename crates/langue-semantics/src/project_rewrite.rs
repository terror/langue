use super::*;

#[derive(Debug, PartialEq)]
pub enum ProjectRewriteError<P> {
  Files(Vec<(P, String, Vec<Diagnostic>)>),
  Replacement(Vec<Diagnostic>),
}

struct Rewritten {
  draft: Draft,
  imports: Vec<Edit>,
  rewrite: Rewrite,
}

pub fn rewrite_project<P: Clone + Ord, T: AsRef<Index> + AsRef<Parse>>(
  language: &Language,
  project: &Project<P, T>,
  search: &Search,
  replacement: &str,
  relative: fn(&P, &P) -> Option<String>,
) -> Result<Vec<(P, String)>, ProjectRewriteError<P>> {
  let mut rewrites = BTreeMap::new();

  let mut failures = Vec::new();

  for (_, path, unit) in project.iter() {
    let text = AsRef::<Parse>::as_ref(unit).syntax().to_string();

    let rewrite = match search.rewrite(&text, replacement) {
      Ok(rewrite) => rewrite,
      Err(RewriteError::Replacement(diagnostics)) => {
        return Err(ProjectRewriteError::Replacement(diagnostics));
      }
      Err(RewriteError::Syntax { errors, output }) => {
        failures.push((path.clone(), output, errors));
        continue;
      }
    };

    if rewrite.output == text {
      continue;
    }

    match hygiene(language, &text, rewrite) {
      Ok(rewrite) => {
        rewrites.insert(path.clone(), rewrite);
      }
      Err(diagnostics) => failures.push((path.clone(), text, diagnostics)),
    }
  }

  if !failures.is_empty() {
    return Err(ProjectRewriteError::Files(failures));
  }

  let imports = imports(language, project, &rewrites, relative);

  let mut rewritten = BTreeMap::new();

  for (path, rewrite) in rewrites {
    let parse = language.parse(&rewrite.output);

    let index = Index::new(language, &parse);

    let edits = imports
      .get(&path)
      .and_then(|imports| Import::insertion(language, &parse, &index, imports))
      .unwrap_or_default();

    let mut text = rewrite.output.clone();

    for edit in edits.iter().rev() {
      edit.apply(&mut text);
    }

    let parse = language.parse(&text);

    let index = Index::new(language, &parse);

    rewritten.insert(
      path,
      Rewritten {
        draft: Draft { index, parse },
        imports: edits,
        rewrite,
      },
    );
  }

  let diagnostics = validate(language, project, &rewritten);

  if !diagnostics.is_empty() {
    return Err(ProjectRewriteError::Files(
      diagnostics
        .into_iter()
        .map(|(path, diagnostics)| {
          let text = match rewritten.get(&path) {
            Some(rewritten) => rewritten.draft.parse.syntax().to_string(),
            None => project
              .id(&path)
              .and_then(|file| project.get(file))
              .map_or_else(String::new, |unit| {
                AsRef::<Parse>::as_ref(unit).syntax().to_string()
              }),
          };

          (path, text, diagnostics)
        })
        .collect(),
    ));
  }

  Ok(
    rewritten
      .into_iter()
      .map(|(path, rewritten)| {
        (path, rewritten.draft.parse.syntax().to_string())
      })
      .collect(),
  )
}

fn ambiguities<P: Clone + Ord, U: AsRef<Index>>(
  language: &Language,
  project: &Project<P, U>,
  file: FileId,
  parse: &Parse,
) -> Vec<Diagnostic> {
  project
    .diagnostics(language, file, parse)
    .into_iter()
    .filter(|diagnostic| diagnostic.code == Some("ambiguous_name"))
    .collect()
}

fn imports<P: Clone + Ord, T: AsRef<Index> + AsRef<Parse>>(
  language: &Language,
  project: &Project<P, T>,
  rewrites: &BTreeMap<P, Rewrite>,
  relative: fn(&P, &P) -> Option<String>,
) -> BTreeMap<P, Vec<String>> {
  let Some((template, content)) = Import::project_template(language, project)
  else {
    return BTreeMap::new();
  };

  let drafts = rewrites
    .iter()
    .map(|(path, rewrite)| {
      let parse = language.parse(&rewrite.output);

      let index = Index::new(language, &parse);

      (path.clone(), Draft { index, parse })
    })
    .collect::<BTreeMap<P, Draft>>();

  let after = scratch(language, project, &drafts);

  let mut imports = BTreeMap::new();

  for (path, draft) in &drafts {
    let Some(file) = after.id(path) else {
      continue;
    };

    let rewrite = &rewrites[path];

    let mut targets = BTreeSet::new();

    for reference in &draft.index.references {
      if rewrite.input(reference.range.start).is_some()
        || reference.builtin.is_some()
        || after.identity(file, reference).is_some()
      {
        continue;
      }

      if let [target] = after.importable(file, reference).as_slice()
        && let Some(target) = after.path(*target)
      {
        targets.insert(target.clone());
      }
    }

    let texts = targets
      .iter()
      .filter_map(|target| {
        let target = relative(path, target)?;

        Some(format!(
          "{}{target}{}",
          &template[..content.start],
          &template[content.end..],
        ))
      })
      .collect::<Vec<String>>();

    if !texts.is_empty() {
      imports.insert(path.clone(), texts);
    }
  }

  imports
}

fn scratch<P: Clone + Ord, T: AsRef<Index> + AsRef<Parse>>(
  language: &Language,
  project: &Project<P, T>,
  drafts: &BTreeMap<P, Draft>,
) -> Project<P, Draft> {
  let units = project
    .iter()
    .map(|(_, path, unit)| {
      let draft = drafts.get(path).cloned().unwrap_or_else(|| Draft {
        index: AsRef::<Index>::as_ref(unit).clone(),
        parse: AsRef::<Parse>::as_ref(unit).clone(),
      });

      (path.clone(), draft)
    })
    .collect::<Vec<(P, Draft)>>();

  project.rebuild(language, units)
}

fn validate<P: Clone + Ord, T: AsRef<Index> + AsRef<Parse>>(
  language: &Language,
  project: &Project<P, T>,
  rewritten: &BTreeMap<P, Rewritten>,
) -> Vec<(P, Vec<Diagnostic>)> {
  let drafts = rewritten
    .iter()
    .map(|(path, rewritten)| (path.clone(), rewritten.draft.clone()))
    .collect::<BTreeMap<P, Draft>>();

  let after = scratch(language, project, &drafts);

  let map = |path: &P, offset: usize| match rewritten.get(path) {
    Some(rewritten) => {
      Semantics::shift(&rewritten.imports, rewritten.rewrite.output(offset)?)
    }
    None => Some(offset),
  };

  let mut diagnostics = BTreeMap::<P, Vec<Diagnostic>>::new();

  for (file, path, unit) in project.iter() {
    let Some(moved) = after.id(path) else {
      continue;
    };

    let index = &after.get(moved).map(|draft| &draft.index);

    let Some(index) = index else {
      continue;
    };

    for reference in &AsRef::<Index>::as_ref(unit).references {
      let Some(offset) = map(path, reference.range.start) else {
        continue;
      };

      let Some(carried) = index.reference_starting_at(offset) else {
        continue;
      };

      let carried = &index.references[carried];

      let expected = match project.identity(file, reference) {
        Some((path, offset)) => {
          map(&path, offset).map(|offset| Some((path, offset)))
        }
        None => Some(None),
      };

      let actual = after.identity(moved, carried);

      if expected == Some(actual.clone()) {
        continue;
      }

      let message = if actual.is_some() {
        format!("rewrite captures `{}`", carried.name)
      } else {
        format!("rewrite leaves `{}` undefined", carried.name)
      };

      diagnostics
        .entry(path.clone())
        .or_default()
        .push(Diagnostic::new(message, carried.range.clone()));
    }

    let before =
      ambiguities(language, project, file, AsRef::<Parse>::as_ref(unit))
        .iter()
        .filter_map(|diagnostic| map(path, diagnostic.range.start))
        .collect::<BTreeSet<usize>>();

    let parse = drafts
      .get(path)
      .map_or_else(|| AsRef::<Parse>::as_ref(unit), |draft| &draft.parse);

    for diagnostic in ambiguities(language, &after, moved, parse) {
      if before.contains(&diagnostic.range.start) {
        continue;
      }

      let Some(reference) = index.reference_starting_at(diagnostic.range.start)
      else {
        continue;
      };

      diagnostics
        .entry(path.clone())
        .or_default()
        .push(Diagnostic::new(
          format!(
            "rewrite makes `{}` ambiguous",
            index.references[reference].name
          ),
          diagnostic.range,
        ));
    }
  }

  diagnostics.into_iter().collect()
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn rewrite_project() {
    #[track_caller]
    fn case(
      files: &[(&str, &str)],
      pattern: &str,
      replacement: &str,
      expected: Result<&[(&str, &str)], ProjectRewriteError<String>>,
    ) {
      let language = r#"
        grammar foo;
        kind bar: hoisted @export;
        token name = /[a-z]+/;
        token path = /"[^"]*"/;
        trivia space = /\s+/;
        Items = Item*;
        Item @inline = Import | Def | Use;
        Import = 'import' path @import;
        Def = 'def' name @def(bar);
        Use = 'use' name @ref(bar);
      "#
      .parse::<Language>()
      .unwrap();

      let mut project =
        Project::new(&language, |_, path: &str| Some(path.to_owned()));

      for (path, text) in files {
        let parse = language.parse(text);

        let index = Index::new(&language, &parse);

        project.insert(&language, (*path).to_owned(), Draft { index, parse });
      }

      let search = Search::new(&language, pattern).unwrap();

      assert_eq!(
        super::rewrite_project(
          &language,
          &project,
          &search,
          replacement,
          |_, to| { Some(to.clone()) }
        ),
        expected.map(|expected| {
          expected
            .iter()
            .map(|(path, text)| ((*path).to_owned(), (*text).to_owned()))
            .collect()
        }),
      );
    }

    case(&[("a", "def baz")], "use $x", "use $x", Ok(&[]));
    case(
      &[("a", "def baz"), ("b", "def qux\nuse qux")],
      "use qux",
      "use baz",
      Ok(&[("b", "import \"a\"\ndef qux\nuse baz")]),
    );
    case(
      &[("a", "def baz"), ("b", "import \"a\"\nuse baz")],
      "def baz",
      "def qux",
      Err(ProjectRewriteError::Files(vec![(
        "b".into(),
        "import \"a\"\nuse baz".into(),
        vec![Diagnostic::new("rewrite leaves `baz` undefined", 15..18)],
      )])),
    );
    case(
      &[
        ("a", "def baz"),
        ("b", "def qux"),
        ("c", "import \"a\"\nimport \"b\"\nuse baz"),
      ],
      "def qux",
      "def baz",
      Err(ProjectRewriteError::Files(vec![(
        "c".into(),
        "import \"a\"\nimport \"b\"\nuse baz".into(),
        vec![Diagnostic::new("rewrite makes `baz` ambiguous", 26..29)],
      )])),
    );
    case(
      &[("a", "use baz")],
      "use $x",
      "use $y",
      Err(ProjectRewriteError::Replacement(vec![Diagnostic::new(
        "unknown metavariable `$y`",
        4..6,
      )])),
    );
  }
}
