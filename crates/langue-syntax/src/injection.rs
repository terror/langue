use super::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Injection {
  pub language: String,
  pub range: Range<usize>,
}
