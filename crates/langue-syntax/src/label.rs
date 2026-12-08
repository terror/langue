use super::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Label {
  pub file: Option<FileId>,
  pub message: String,
  pub range: Range<usize>,
}
