use super::*;

pub fn build(grammar: impl AsRef<Path>) -> io::Result<()> {
  let grammar = grammar.as_ref();

  let directory = env::var_os("OUT_DIR")
    .ok_or_else(|| io::Error::other("`OUT_DIR` is not set"))?;

  emit(grammar, Path::new(&directory))?;

  println!("cargo:rerun-if-changed={}", utf8(grammar)?);

  Ok(())
}

fn emit(grammar: &Path, directory: &Path) -> io::Result<()> {
  let source = fs::read_to_string(grammar)?;

  let artifacts = Backend::Rust.generate(&source).map_err(|diagnostics| {
    let path = grammar.display();

    io::Error::new(
      io::ErrorKind::InvalidData,
      diagnostics
        .iter()
        .map(|diagnostic| {
          let prefix = &source[..diagnostic.range.start];

          let line = prefix.matches('\n').count() + 1;

          let column = prefix
            .rfind('\n')
            .map_or(prefix, |newline| &prefix[newline + 1..])
            .chars()
            .count()
            + 1;

          format!("{path}:{line}:{column}: {}", diagnostic.message)
        })
        .collect::<Vec<String>>()
        .join("\n"),
    )
  })?;

  let stem = grammar.file_stem().ok_or_else(|| {
    io::Error::other(format!("`{}` has no file name", grammar.display()))
  })?;

  fs::write(
    directory.join(stem).with_extension("rs"),
    artifacts
      .into_iter()
      .map(|artifact| artifact.contents)
      .collect::<String>(),
  )
}

fn utf8(path: &Path) -> io::Result<&str> {
  path.to_str().ok_or_else(|| {
    io::Error::new(
      io::ErrorKind::InvalidData,
      format!("`{}` is not valid UTF-8", path.display()),
    )
  })
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq, tempfile::TempDir};

  #[test]
  fn emit() {
    let directory = TempDir::new().unwrap();

    let grammar = directory.path().join("foo.langue");

    fs::write(&grammar, "grammar foo; Bar = 'baz';").unwrap();

    super::emit(&grammar, directory.path()).unwrap();

    assert_eq!(
      fs::read_to_string(directory.path().join("foo.rs")).unwrap(),
      Backend::Rust.generate("grammar foo; Bar = 'baz';").unwrap()[0].contents,
    );
  }

  #[test]
  fn invalid() {
    let directory = TempDir::new().unwrap();

    let grammar = directory.path().join("foo.langue");

    fs::write(&grammar, "grammar foo;\nBar = Baz: 'baz' | 'qux';").unwrap();

    assert_eq!(
      super::emit(&grammar, directory.path())
        .unwrap_err()
        .to_string(),
      format!(
        "{}:2:1: cannot generate `Bar`: rule mixes labeled and unlabeled alternatives",
        grammar.display(),
      ),
    );
  }
}
