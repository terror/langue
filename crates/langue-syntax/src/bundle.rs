use super::*;

#[derive(Debug)]
pub struct Bundle {
  diagnostics: Vec<Diagnostic>,
  files: Vec<BundleFile>,
  text: String,
}

impl Bundle {
  fn add(
    &mut self,
    path: PathBuf,
    source: String,
  ) -> Vec<(PathBuf, String, Range<usize>)> {
    let root = self.files.is_empty();

    if !root {
      self.text.push('\n');
    }

    let offset = self.text.len();

    let mut text = source.clone();

    let imports = match Parser::parse(&source) {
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
      let index = self
        .files
        .partition_point(|file| file.offset <= diagnostic.range.start)
        .saturating_sub(1);

      files[index].2.push(self.files[index].localize(diagnostic));
    }

    files
  }

  pub fn load(path: impl AsRef<Path>) -> io::Result<Self> {
    let path = path.as_ref();

    let mut bundle = Self {
      diagnostics: Vec::new(),
      files: Vec::new(),
      text: String::new(),
    };

    let mut loaded = HashSet::from([path.canonicalize()?]);

    let mut pending =
      VecDeque::from([(path.to_owned(), fs::read_to_string(path)?)]);

    while let Some((path, source)) = pending.pop_front() {
      for (import, text, range) in bundle.add(path, source) {
        let source = match import.canonicalize() {
          Ok(canonical) => {
            if !loaded.insert(canonical) {
              continue;
            }

            fs::read_to_string(&import)
          }
          Err(error) => Err(error),
        };

        match source {
          Ok(source) => pending.push_back((import, source)),
          Err(error) => bundle.diagnostics.push(Diagnostic::new(
            format!("failed to read import {text}: {error}"),
            range,
          )),
        }
      }
    }

    Ok(bundle)
  }

  pub fn paths(&self) -> impl Iterator<Item = &Path> {
    self.files.iter().map(|file| file.path.as_path())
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
}
