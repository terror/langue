use super::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Input {
  pub case: Case,
  pub file: Option<String>,
  pub grammar: Option<usize>,
  pub(crate) section: usize,
  pub snapshot: bool,
  pub tag: String,
}
