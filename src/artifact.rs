use super::*;

#[derive(Debug, PartialEq)]
pub struct Artifact {
  pub contents: String,
  pub path: PathBuf,
}

impl Artifact {
  pub(crate) fn new(path: &str, contents: impl Display) -> Self {
    Self {
      contents: contents.to_string(),
      path: path.into(),
    }
  }
}
