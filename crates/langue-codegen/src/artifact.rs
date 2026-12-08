use super::*;

#[derive(Debug, PartialEq)]
pub struct Artifact {
  pub contents: String,
  pub path: PathBuf,
}

impl Artifact {
  pub(crate) fn json(path: &str, value: &Value) -> Self {
    Self::new(path, format!("{value:#}\n"))
  }

  pub(crate) fn nest(self, directory: &str) -> Self {
    Self {
      path: Path::new(directory).join(self.path),
      ..self
    }
  }

  pub(crate) fn new(path: &str, contents: impl Display) -> Self {
    Self {
      contents: contents.to_string(),
      path: path.into(),
    }
  }

  pub(crate) fn toml(path: &str, value: &Value) -> Self {
    Self::new(path, toml::to_string(value).unwrap())
  }
}
