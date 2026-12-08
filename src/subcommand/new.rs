use super::*;

const FILES: [(&str, &str); 11] = [
  (".github/workflows/ci.yaml", include_str!("new/ci.yaml")),
  (".gitignore", include_str!("new/gitignore")),
  ("Cargo.toml", include_str!("new/manifest.toml")),
  ("build.rs", include_str!("new/build.rs")),
  ("example.{{name}}", include_str!("new/example")),
  ("src/lib.rs", include_str!("new/lib.rs")),
  ("src/main.rs", include_str!("new/main.rs")),
  ("tests/example.rs", include_str!("new/test.rs")),
  ("tests/fixtures.rs", include_str!("new/fixtures.rs")),
  ("tests/{{name}}.test", include_str!("new/fixture.test")),
  ("{{name}}.langue", include_str!("new/grammar.langue")),
];

#[derive(Debug, Parser)]
pub(crate) struct New {
  name: String,
}

impl New {
  pub(crate) fn run(self) -> Result {
    ensure!(valid(&self.name), error::Name { name: self.name });

    let root = PathBuf::from(&self.name);

    fs::create_dir(&root).context(error::Create { path: &root })?;

    for (path, contents) in FILES {
      let path = root.join(path.replace("{{name}}", &self.name));

      if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).context(error::Write { path: parent })?;
      }

      fs::write(&path, contents.replace("{{name}}", &self.name))
        .context(error::Write { path })?;
    }

    eprint!(
      "{}",
      include_str!("new/next").replace("{{name}}", &self.name)
    );

    Ok(())
  }
}

fn valid(name: &str) -> bool {
  let mut characters = name.chars();

  characters
    .next()
    .is_some_and(|character| character.is_ascii_lowercase())
    && characters.all(|character| {
      character.is_ascii_lowercase()
        || character.is_ascii_digit()
        || character == '_'
    })
}
