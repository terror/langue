#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct FileId(usize);

impl FileId {
  #[must_use]
  pub fn index(self) -> usize {
    self.0
  }

  #[must_use]
  pub fn new(index: usize) -> Self {
    Self(index)
  }
}
