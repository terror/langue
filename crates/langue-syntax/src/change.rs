use super::*;

#[derive(Clone, Debug, PartialEq)]
pub enum Change {
  Delete {
    kind: SyntaxKind,
    old: Range<usize>,
  },
  Insert {
    kind: SyntaxKind,
    new: Range<usize>,
  },
  Update {
    kind: SyntaxKind,
    new: Range<usize>,
    old: Range<usize>,
  },
}

impl Change {
  #[must_use]
  pub fn kind(&self) -> SyntaxKind {
    match self {
      Self::Delete { kind, .. }
      | Self::Insert { kind, .. }
      | Self::Update { kind, .. } => *kind,
    }
  }

  #[must_use]
  pub fn new_range(&self) -> Option<Range<usize>> {
    match self {
      Self::Delete { .. } => None,
      Self::Insert { new, .. } | Self::Update { new, .. } => Some(new.clone()),
    }
  }

  #[must_use]
  pub fn old_range(&self) -> Option<Range<usize>> {
    match self {
      Self::Delete { old, .. } | Self::Update { old, .. } => Some(old.clone()),
      Self::Insert { .. } => None,
    }
  }
}
