#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SyntaxKind(pub u16);

impl SyntaxKind {
  pub const BOM: Self = Self(u16::MAX - 1);
  pub const ELLIPSIS: Self = Self(u16::MAX - 2);
  pub const ERROR: Self = Self(1);
  pub const ERROR_TOKEN: Self = Self(2);
  pub const HOLE: Self = Self(u16::MAX);
  pub const ROOT: Self = Self(0);
}

impl From<SyntaxKind> for rowan::SyntaxKind {
  fn from(kind: SyntaxKind) -> Self {
    Self(kind.0)
  }
}
