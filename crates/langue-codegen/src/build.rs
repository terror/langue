use super::*;

pub fn build(grammar: impl AsRef<Path>) -> io::Result<()> {
  let grammar = grammar.as_ref();

  let directory = env::var_os("OUT_DIR")
    .ok_or_else(|| io::Error::other("`OUT_DIR` is not set"))?;

  for path in emit(grammar, Path::new(&directory))?.paths() {
    println!("cargo:rerun-if-changed={}", utf8(path)?);
  }

  let messages = grammar.with_extension("messages");

  if messages.exists() {
    println!("cargo:rerun-if-changed={}", utf8(&messages)?);
  }

  Ok(())
}

fn emit(grammar: &Path, directory: &Path) -> io::Result<Bundle> {
  let bundle = Bundle::load(grammar)?;

  let messages = messages(grammar)?;

  let result = if bundle.diagnostics().is_empty() {
    Backend::Rust.generate(bundle.text(), messages.as_deref())
  } else {
    Err(bundle.diagnostics().to_vec())
  };

  let artifacts =
    result.map_err(|diagnostics| invalid_bundle(&bundle, diagnostics))?;

  if let Some(messages) = &messages {
    let mut language = bundle
      .text()
      .parse::<Language>()
      .map_err(|diagnostics| invalid_bundle(&bundle, diagnostics))?;

    let diagnostics = language.messages(messages);

    if !diagnostics.is_empty() {
      return Err(invalid(
        &grammar.with_extension("messages"),
        messages,
        &diagnostics,
      ));
    }
  }

  let stem = grammar.file_stem().ok_or_else(|| {
    io::Error::other(format!("`{}` has no file name", grammar.display()))
  })?;

  fs::write(
    directory.join(stem).with_extension("rs"),
    artifacts
      .into_iter()
      .map(|artifact| artifact.contents)
      .collect::<String>(),
  )?;

  Ok(bundle)
}

fn invalid(path: &Path, text: &str, diagnostics: &[Diagnostic]) -> io::Error {
  let path = path.display();

  io::Error::new(
    io::ErrorKind::InvalidData,
    diagnostics
      .iter()
      .map(|diagnostic| format!("{path}:{}", diagnostic.display(text)))
      .collect::<Vec<String>>()
      .join("\n"),
  )
}

fn invalid_bundle(bundle: &Bundle, diagnostics: Vec<Diagnostic>) -> io::Error {
  io::Error::new(
    io::ErrorKind::InvalidData,
    bundle
      .files(diagnostics)
      .into_iter()
      .flat_map(|(path, source, diagnostics)| {
        diagnostics
          .iter()
          .map(|diagnostic| {
            format!("{}:{}", path.display(), diagnostic.display(source))
          })
          .collect::<Vec<String>>()
      })
      .collect::<Vec<String>>()
      .join("\n"),
  )
}

fn messages(grammar: &Path) -> io::Result<Option<String>> {
  match fs::read_to_string(grammar.with_extension("messages")) {
    Ok(text) => Ok(Some(text)),
    Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
    Err(error) => Err(error),
  }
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
      Backend::Rust
        .generate("grammar foo; Bar = 'baz';", None)
        .unwrap()[0]
        .contents,
    );
  }

  #[test]
  fn emit_messages() {
    let directory = TempDir::new().unwrap();

    let grammar = directory.path().join("foo.langue");

    fs::write(&grammar, "grammar foo; Bar = 'baz';").unwrap();

    fs::write(directory.path().join("foo.messages"), "> qux\nquux\n").unwrap();

    super::emit(&grammar, directory.path()).unwrap();

    assert_eq!(
      fs::read_to_string(directory.path().join("foo.rs")).unwrap(),
      Backend::Rust
        .generate("grammar foo; Bar = 'baz';", Some("> qux\nquux\n"))
        .unwrap()[0]
        .contents,
    );
  }

  #[test]
  fn invalid_messages() {
    let directory = TempDir::new().unwrap();

    let grammar = directory.path().join("foo.langue");

    fs::write(&grammar, "grammar foo; Bar = 'baz';").unwrap();

    let messages = directory.path().join("foo.messages");

    fs::write(&messages, "> baz\nqux\n").unwrap();

    assert_eq!(
      super::emit(&grammar, directory.path())
        .unwrap_err()
        .to_string(),
      format!(
        "{}:1:1: error: `baz` does not reach an error",
        messages.display(),
      ),
    );
  }

  #[test]
  fn import() {
    let directory = TempDir::new().unwrap();

    let grammar = directory.path().join("foo.langue");

    fs::write(&grammar, "grammar foo; import 'bar.langue';").unwrap();

    fs::write(
      directory.path().join("bar.langue"),
      "grammar bar; Baz = 'qux';",
    )
    .unwrap();

    assert_eq!(
      super::emit(&grammar, directory.path())
        .unwrap()
        .paths()
        .collect::<Vec<&Path>>(),
      [grammar.clone(), directory.path().join("bar.langue")],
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
        "{}:2:1: error: cannot generate `Bar`: rule mixes labeled and unlabeled alternatives",
        grammar.display(),
      ),
    );
  }
}
