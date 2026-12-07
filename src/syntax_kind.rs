#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SyntaxKind(pub u16);

impl SyntaxKind {
  pub const ERROR: Self = Self(1);
  pub const ERROR_TOKEN: Self = Self(2);
  pub const ROOT: Self = Self(0);
}
