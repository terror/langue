use super::*;

#[derive(Debug, Default)]
pub(crate) struct ModeTable {
  pub(crate) live: Vec<Vec<SyntaxKind>>,
  pub(crate) matched: Vec<Option<SyntaxKind>>,
}
