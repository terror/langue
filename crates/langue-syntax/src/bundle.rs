use super::*;

#[derive(Debug)]
pub struct Bundle {
  diagnostics: Vec<Diagnostic>,
  files: Vec<BundleFile>,
  languages: Vec<BundleLanguage>,
  loader: Loader,
  text: String,
}

impl Bundle {
  fn add(
    &mut self,
    path: &Path,
    source: String,
    import: Option<Range<usize>>,
  ) -> Vec<(PathBuf, String, Range<usize>)> {
    let path = self.loader.resolve(path);

    let root = self.files.is_empty();

    if !root {
      self.text.push('\n');
    }

    let offset = self.text.len();

    let mut text = source.clone();

    let parsed = if root {
      Parser::parse(&source)
    } else {
      Parser::parse_import(&source)
    };

    let imports = match parsed {
      Ok(grammar) => {
        let header = (!root).then_some(grammar.header.clone());

        let bom = (!root && source.starts_with('\u{feff}'))
          .then_some(0..'\u{feff}'.len_utf8());

        for range in bom
          .into_iter()
          .chain(header)
          .chain(grammar.imports.iter().map(|import| import.range.clone()))
        {
          Self::blank(&mut text, range);
        }

        let directory = path.parent().unwrap_or(Path::new(""));

        self
          .languages
          .extend(grammar.languages.iter().map(|language| BundleLanguage {
            name: language.name.text.into(),
            path: directory.join(language.path.unescape()),
            range: offset + language.path.offset
              ..offset + language.path.range().end,
            text: language.path.text.into(),
          }));

        grammar
          .imports
          .iter()
          .map(|import| {
            (
              directory.join(import.path.unescape()),
              import.path.text.to_owned(),
              offset + import.path.offset..offset + import.path.range().end,
            )
          })
          .collect()
      }
      Err(diagnostics) => {
        if !root {
          self.diagnostics.extend(
            diagnostics
              .into_iter()
              .map(|diagnostic| Self::shift(diagnostic, offset)),
          );
        }

        Vec::new()
      }
    };

    self.text.push_str(&text);

    self.files.push(BundleFile {
      import,
      offset,
      path,
      source,
    });

    imports
  }

  fn blank(text: &mut String, range: Range<usize>) {
    let blank = text[range.clone()]
      .chars()
      .map(|character| {
        if character == '\n' {
          "\n".into()
        } else {
          " ".repeat(character.len_utf8())
        }
      })
      .collect::<String>();

    text.replace_range(range, &blank);
  }

  #[must_use]
  pub fn diagnostics(&self) -> &[Diagnostic] {
    &self.diagnostics
  }

  fn file(&self, offset: usize) -> usize {
    self
      .files
      .partition_point(|file| file.offset <= offset)
      .saturating_sub(1)
  }

  #[must_use]
  pub fn files(
    &self,
    diagnostics: Vec<Diagnostic>,
  ) -> Vec<(&Path, &str, Vec<Diagnostic>)> {
    let mut files = self
      .files
      .iter()
      .map(|file| (file.path.as_path(), file.source.as_str(), Vec::new()))
      .collect::<Vec<(&Path, &str, Vec<Diagnostic>)>>();

    for diagnostic in diagnostics {
      let index = self.file(diagnostic.range.start);

      files[index].2.push(self.files[index].localize(diagnostic));
    }

    files
  }

  fn importer(&self, index: usize) -> Option<Range<usize>> {
    let import = self.files[index].import.clone()?;

    let index = self.file(import.start);

    if index == 0 {
      return Some(import);
    }

    self.importer(index)
  }

  pub fn language_paths(&self) -> impl Iterator<Item = &Path> {
    self
      .languages
      .iter()
      .map(|language| language.path.as_path())
  }

  #[must_use]
  pub fn languages(&self) -> (Vec<(String, Language)>, Vec<Diagnostic>) {
    let mut loading = self
      .files
      .first()
      .and_then(|file| self.loader.canonicalize(&file.path).ok())
      .into_iter()
      .collect::<Vec<PathBuf>>();

    self.languages_from(&mut loading)
  }

  pub(crate) fn languages_from(
    &self,
    loading: &mut Vec<PathBuf>,
  ) -> (Vec<(String, Language)>, Vec<Diagnostic>) {
    let mut languages = Vec::new();

    let mut diagnostics = Vec::new();

    for declaration in &self.languages {
      match declaration.load(loading, &self.loader) {
        Ok(Some(language)) => {
          languages.push((declaration.name.clone(), language));
        }
        Ok(None) => {}
        Err(error) => diagnostics.push(
          Diagnostic::warning(
            format!(
              "failed to load language `{}` from {}: {error}",
              declaration.name, declaration.text,
            ),
            declaration.range.clone(),
          )
          .code("unresolved_language"),
        ),
      }
    }

    (languages, diagnostics)
  }

  pub fn load(path: impl AsRef<Path>) -> io::Result<Self> {
    Self::open(path.as_ref(), Loader::Disk)
  }

  #[must_use]
  pub fn memory(path: &Path, files: BTreeMap<PathBuf, String>) -> Self {
    let loader = Loader::Memory(Arc::new(files));

    let source = loader.read(path).unwrap_or_default();

    Self::with_loader(path, source, loader)
  }

  #[must_use]
  pub fn new(path: &Path, source: String) -> Self {
    Self::with_loader(path, source, Loader::Disk)
  }

  pub(crate) fn open(path: &Path, loader: Loader) -> io::Result<Self> {
    let source = loader.read(path)?;
    Ok(Self::with_loader(path, source, loader))
  }

  #[must_use]
  pub fn package(&self) -> (String, Vec<(String, String)>) {
    let prefix = Parser::parse(&self.text).map_or_else(
      |_| "grammar".to_owned(),
      |grammar| grammar.name.text.into(),
    );

    let mut names = self
      .files
      .first()
      .and_then(|file| self.loader.canonicalize(&file.path).ok())
      .map(|path| (path, format!("{prefix}.langue")))
      .into_iter()
      .collect::<HashMap<PathBuf, String>>();

    let mut pending = VecDeque::new();

    let text = self.rewrite(&prefix, &mut names, &mut pending);

    let mut languages = Vec::new();

    while let Some((name, bundle)) = pending.pop_front() {
      let text = bundle.rewrite(&prefix, &mut names, &mut pending);
      languages.push((name, text));
    }

    (text, languages)
  }

  pub fn paths(&self) -> impl Iterator<Item = &Path> {
    self.files.iter().map(|file| file.path.as_path())
  }

  fn rewrite(
    &self,
    prefix: &str,
    names: &mut HashMap<PathBuf, String>,
    pending: &mut VecDeque<(String, Bundle)>,
  ) -> String {
    let mut replacements = Vec::new();

    for language in &self.languages {
      let Ok(canonical) = self.loader.canonicalize(&language.path) else {
        continue;
      };

      let name = if let Some(name) = names.get(&canonical) {
        name.clone()
      } else {
        let Ok(bundle) = Bundle::open(&language.path, self.loader.clone())
        else {
          continue;
        };

        let name = (1..=names.len() + 1)
          .map(|index| {
            if index == 1 {
              format!("{prefix}.{}.langue", language.name)
            } else {
              format!("{prefix}.{}-{index}.langue", language.name)
            }
          })
          .find(|name| !names.values().any(|other| other == name))
          .unwrap_or_default();

        names.insert(canonical, name.clone());

        pending.push_back((name.clone(), bundle));

        name
      };

      replacements.push((language.range.clone(), format!("'{name}'")));
    }

    let mut text = self.text.clone();

    for (range, replacement) in replacements.into_iter().rev() {
      text.replace_range(range, &replacement);
    }

    text
  }

  #[must_use]
  pub fn root(&self, diagnostics: Vec<Diagnostic>) -> Vec<Diagnostic> {
    let root = &self.files[0];

    let directory = root.path.parent().unwrap_or(Path::new(""));

    diagnostics
      .into_iter()
      .filter_map(|diagnostic| {
        let index = self.file(diagnostic.range.start);

        if index == 0 {
          return Some(root.localize(diagnostic));
        }

        let path = &self.files[index].path;

        let path = path.strip_prefix(directory).unwrap_or(path);

        Some(root.localize(Diagnostic {
          fixes: Vec::new(),
          message: format!("{}: {}", path.display(), diagnostic.message),
          range: self.importer(index)?,
          ..diagnostic
        }))
      })
      .collect()
  }

  fn shift(diagnostic: Diagnostic, offset: usize) -> Diagnostic {
    Diagnostic {
      range: diagnostic.range.start + offset..diagnostic.range.end + offset,
      ..diagnostic
    }
  }

  #[must_use]
  pub fn text(&self) -> &str {
    &self.text
  }

  pub(crate) fn with_loader(
    path: &Path,
    source: String,
    loader: Loader,
  ) -> Self {
    let mut bundle = Self {
      diagnostics: Vec::new(),
      files: Vec::new(),
      languages: Vec::new(),
      loader,
      text: String::new(),
    };

    let mut visited = HashSet::from([bundle
      .loader
      .canonicalize(path)
      .unwrap_or_else(|_| path.to_owned())]);

    let mut pending = VecDeque::from([(path.to_owned(), source, None)]);

    while let Some((path, source, import)) = pending.pop_front() {
      for (import, text, range) in bundle.add(&path, source, import) {
        let source = match bundle.loader.canonicalize(&import) {
          Ok(canonical) => {
            if !visited.insert(canonical) {
              continue;
            }

            bundle.loader.read(&import)
          }
          Err(error) => Err(error),
        };

        match source {
          Ok(source) => pending.push_back((import, source, Some(range))),
          Err(error) => bundle.diagnostics.push(Diagnostic::new(
            format!("failed to read import {text}: {error}"),
            range,
          )),
        }
      }
    }

    bundle
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq, tempfile::TempDir};

  fn load(files: &[(&str, &str)]) -> (TempDir, Bundle) {
    let directory = TempDir::new().unwrap();

    for (path, contents) in files {
      let path = directory.path().join(path);
      fs::create_dir_all(path.parent().unwrap()).unwrap();
      fs::write(path, contents).unwrap();
    }

    let bundle = Bundle::load(directory.path().join(files[0].0)).unwrap();

    (directory, bundle)
  }

  #[test]
  fn bom() {
    let (_directory, bundle) = load(&[
      ("foo.langue", "grammar foo; import 'bar.langue'; Foo = bar;"),
      ("bar.langue", "\u{feff}grammar bar; token bar = /a/;"),
    ]);

    assert_eq!(
      bundle.text(),
      "grammar foo;                      Foo = bar;\n                token bar = /a/;",
    );

    assert_eq!(check(bundle.text()), []);
  }

  #[test]
  fn files() {
    let (_directory, bundle) = load(&[
      (
        "foo.langue",
        "grammar foo; import 'bar.langue'; token baz = /a/; Qux = baz;",
      ),
      ("bar.langue", "grammar bar; token baz = /b/;"),
    ]);

    assert_eq!(
      bundle
        .files(check(bundle.text()))
        .into_iter()
        .map(|(_, source, diagnostics)| (source, diagnostics))
        .collect::<Vec<(&str, Vec<Diagnostic>)>>(),
      [
        (
          "grammar foo; import 'bar.langue'; token baz = /a/; Qux = baz;",
          Vec::new(),
        ),
        (
          "grammar bar; token baz = /b/;",
          vec![
            Diagnostic::new("duplicate definition of `baz`", 19..22)
              .code("duplicate_definition"),
          ],
        ),
      ],
    );
  }

  #[test]
  fn imports() {
    let (directory, bundle) = load(&[
      (
        "foo.langue",
        "grammar foo; import 'bar/baz.langue'; import 'qux.langue'; Foo = baz qux;",
      ),
      (
        "bar/baz.langue",
        "grammar baz; import '../qux.langue'; token baz = /baz/;",
      ),
      ("qux.langue", "grammar qux; token qux = /qux/;"),
    ]);

    assert_eq!(bundle.diagnostics(), []);

    assert_eq!(
      bundle.text(),
      concat!(
        "grammar foo;                                               Foo = baz qux;\n",
        "                                     token baz = /baz/;\n",
        "             token qux = /qux/;",
      ),
    );

    assert_eq!(
      bundle
        .paths()
        .map(|path| path.strip_prefix(directory.path()).unwrap())
        .collect::<Vec<&Path>>(),
      [
        Path::new("foo.langue"),
        Path::new("bar/baz.langue"),
        Path::new("qux.langue"),
      ],
    );

    assert_eq!(check(bundle.text()), []);
  }

  #[test]
  fn invalid() {
    let (directory, bundle) = load(&[
      (
        "foo.langue",
        "grammar foo; import 'bar.langue'; import 'baz.langue';",
      ),
      ("baz.langue", "grammar baz; token qux = quux;"),
    ]);

    assert_eq!(
      bundle
        .files(bundle.diagnostics().to_vec())
        .into_iter()
        .map(|(path, _, diagnostics)| {
          (path.strip_prefix(directory.path()).unwrap(), diagnostics)
        })
        .collect::<Vec<(&Path, Vec<Diagnostic>)>>(),
      [
        (
          Path::new("foo.langue"),
          vec![Diagnostic::new(
            format!(
              "failed to read import 'bar.langue': {}",
              fs::read(directory.path().join("bar.langue")).unwrap_err(),
            ),
            20..32,
          )],
        ),
        (
          Path::new("baz.langue"),
          vec![
            Diagnostic::new("expected regex, found `quux`", 25..29)
              .code("syntax"),
          ],
        ),
      ],
    );
  }

  #[test]
  fn memory() {
    let bundle = Bundle::memory(
      Path::new("foo.langue"),
      BTreeMap::from([
        (
          "foo.langue".into(),
          "grammar foo; import './bar/baz.langue'; language qux = 'qux.langue'; Foo = bar;".into(),
        ),
        ("bar/baz.langue".into(), "token bar = /a/;".into()),
        ("qux.langue".into(), "grammar qux; Qux = 'qux';".into()),
      ]),
    );

    assert_eq!(bundle.diagnostics(), []);

    assert_eq!(
      bundle.paths().collect::<Vec<&Path>>(),
      [Path::new("foo.langue"), Path::new("bar/baz.langue")],
    );

    let (languages, diagnostics) = bundle.languages();

    assert_eq!(diagnostics, []);

    assert_eq!(
      languages
        .into_iter()
        .map(|(name, _)| name)
        .collect::<Vec<String>>(),
      ["qux"],
    );
  }

  #[test]
  fn package() {
    let (_directory, bundle) = load(&[
      (
        "foo.langue",
        "grammar foo; import 'bar/bar.langue'; language baz = 'baz.langue'; language qux = 'qux.langue';",
      ),
      (
        "bar/bar.langue",
        "grammar bar; language baz = 'baz.langue'; language quux = '../foo.langue';",
      ),
      ("baz.langue", "grammar baz; language foo = 'foo.langue';"),
      ("bar/baz.langue", "grammar baz;"),
    ]);

    assert_eq!(
      bundle.package(),
      (
        concat!(
          "grammar foo;                          language baz = 'foo.baz.langue'; language qux = 'qux.langue';\n",
          "             language baz = 'foo.baz-2.langue'; language quux = 'foo.langue';",
        )
        .into(),
        vec![
          (
            "foo.baz.langue".into(),
            "grammar baz; language foo = 'foo.langue';".into(),
          ),
          ("foo.baz-2.langue".into(), "grammar baz;".into()),
        ],
      ),
    );
  }

  #[test]
  fn languages() {
    let (directory, bundle) = load(&[
      (
        "foo.langue",
        "grammar foo; language bar = 'bar/bar.langue'; language baz = 'baz.langue';",
      ),
      (
        "bar/bar.langue",
        "grammar bar; language foo = '../foo.langue'; language qux = 'qux.langue'; Bar = 'a';",
      ),
      ("bar/qux.langue", "grammar qux; Qux = 'b';"),
      ("baz.langue", "grammar baz; Baz = ;"),
    ]);

    assert_eq!(
      bundle
        .language_paths()
        .map(|path| path.strip_prefix(directory.path()).unwrap())
        .collect::<Vec<&Path>>(),
      [Path::new("bar/bar.langue"), Path::new("baz.langue")],
    );

    let (languages, diagnostics) = bundle.languages();

    assert_eq!(
      languages
        .iter()
        .map(|(name, language)| (
          name.as_str(),
          language.embedded.keys().map(String::as_str).collect()
        ))
        .collect::<Vec<(&str, Vec<&str>)>>(),
      [("bar", vec!["qux"])],
    );

    assert_eq!(
      diagnostics,
      [Diagnostic::warning(
        "failed to load language `baz` from 'baz.langue': grammar has errors",
        61..73,
      )
      .code("unresolved_language"),],
    );
  }

  #[test]
  fn headerless() {
    let (_directory, bundle) = load(&[
      ("foo.langue", "grammar foo; import 'bar.langue'; Foo = baz;"),
      ("bar.langue", "token baz = /baz/;"),
    ]);

    assert_eq!(bundle.diagnostics(), []);

    assert_eq!(
      bundle.text(),
      "grammar foo;                      Foo = baz;\ntoken baz = /baz/;",
    );
  }

  #[test]
  fn root() {
    let (_directory, bundle) = load(&[
      ("foo.langue", "grammar foo; import 'bar.langue'; Foo = qux;"),
      ("bar.langue", "grammar bar; import 'baz.langue';"),
      (
        "baz.langue",
        "grammar baz; token qux = /a/; token qux = /b/;",
      ),
    ]);

    assert_eq!(
      bundle.root(check(bundle.text())),
      [
        Diagnostic::new("baz.langue: duplicate definition of `qux`", 20..32)
          .code("duplicate_definition"),
      ],
    );
  }
}
