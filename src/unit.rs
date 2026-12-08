use super::*;

pub(crate) struct Unit {
  pub(crate) index: Index,
  pub(crate) parse: Parse,
}

impl AsRef<Index> for Unit {
  fn as_ref(&self) -> &Index {
    &self.index
  }
}
