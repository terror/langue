#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct FileId(usize);

impl FileId {
  pub(crate) fn index(self) -> usize {
    self.0
  }

  pub(crate) fn new(index: usize) -> Self {
    Self(index)
  }
}
