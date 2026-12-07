use super::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Highlight {
  pub name: String,
  pub range: Range<usize>,
}
