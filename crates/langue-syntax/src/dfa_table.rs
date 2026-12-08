use super::*;

#[derive(Debug, PartialEq)]
pub struct DfaTable {
  pub accepts: Vec<Option<SyntaxKind>>,
  pub classes: Vec<u8>,
  pub ends: Vec<Option<SyntaxKind>>,
  pub transitions: Vec<Vec<usize>>,
}
