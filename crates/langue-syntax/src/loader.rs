use super::*;

#[derive(Clone, Debug)]
pub(crate) enum Loader {
  Disk,
  Memory(Arc<BTreeMap<PathBuf, String>>),
}

impl Loader {
  pub(crate) fn canonicalize(&self, path: &Path) -> io::Result<PathBuf> {
    match self {
      Self::Disk => path.canonicalize(),
      Self::Memory(files) => {
        let path = Self::normalize(path);

        if files.contains_key(&path) {
          Ok(path)
        } else {
          Err(Self::missing())
        }
      }
    }
  }

  fn missing() -> io::Error {
    io::Error::new(io::ErrorKind::NotFound, "file not found")
  }

  fn normalize(path: &Path) -> PathBuf {
    let mut normalized = PathBuf::new();

    for component in path.components() {
      match component {
        Component::CurDir => {}
        Component::ParentDir => {
          normalized.pop();
        }
        Component::Normal(_) | Component::Prefix(_) | Component::RootDir => {
          normalized.push(component);
        }
      }
    }

    normalized
  }

  pub(crate) fn read(&self, path: &Path) -> io::Result<String> {
    match self {
      Self::Disk => fs::read_to_string(path),
      Self::Memory(files) => files
        .get(&Self::normalize(path))
        .cloned()
        .ok_or_else(Self::missing),
    }
  }

  pub(crate) fn resolve(&self, path: &Path) -> PathBuf {
    match self {
      Self::Disk => path.to_owned(),
      Self::Memory(_) => Self::normalize(path),
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn read() {
    #[track_caller]
    fn case(path: &str, expected: Option<&str>) {
      let loader = Loader::Memory(Arc::new(BTreeMap::from([(
        PathBuf::from("/foo/bar.langue"),
        "baz".into(),
      )])));

      assert_eq!(loader.read(Path::new(path)).ok().as_deref(), expected);
    }

    case("/foo/bar.langue", Some("baz"));
    case("/foo/./qux/../bar.langue", Some("baz"));
    case("/bar.langue", None);
  }
}
