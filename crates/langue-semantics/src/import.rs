use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Import {
  pub path: String,
  pub range: Range<usize>,
}
