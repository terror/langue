use super::*;

pub(crate) trait UrlExt: Sized {
  fn from_path(path: &Path) -> Option<Self>;

  fn to_path(&self) -> Option<PathBuf>;
}

#[cfg(not(all(target_family = "wasm", target_os = "unknown")))]
impl UrlExt for lsp_types::Url {
  fn from_path(path: &Path) -> Option<Self> {
    Self::from_file_path(path).ok()
  }

  fn to_path(&self) -> Option<PathBuf> {
    self.to_file_path().ok()
  }
}

#[cfg(all(target_family = "wasm", target_os = "unknown"))]
impl UrlExt for lsp_types::Url {
  fn from_path(_path: &Path) -> Option<Self> {
    None
  }

  fn to_path(&self) -> Option<PathBuf> {
    None
  }
}
