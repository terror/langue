use super::*;

#[derive(Clone)]
pub(crate) struct Draft {
  pub(crate) index: Index,
  pub(crate) parse: Parse,
}

impl AsRef<Index> for Draft {
  fn as_ref(&self) -> &Index {
    &self.index
  }
}

impl AsRef<Parse> for Draft {
  fn as_ref(&self) -> &Parse {
    &self.parse
  }
}
