use super::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Label {
  pub message: String,
  pub range: Range<usize>,
}
