use super::*;

#[derive(Clone, Debug)]
pub(crate) enum Source {
  Disk(Document),
  Open(Entry),
}

impl Source {
  pub(crate) fn document(&self) -> &Document {
    match self {
      Self::Disk(document) => document,
      Self::Open(entry) => &entry.document,
    }
  }

  pub(crate) fn entry(&self) -> Option<&Entry> {
    match self {
      Self::Disk(_) => None,
      Self::Open(entry) => Some(entry),
    }
  }
}
