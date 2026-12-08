use super::*;

#[derive(Clone, Debug)]
pub struct Reference {
  pub builtin: Option<usize>,
  pub kinds: Vec<usize>,
  pub lookup: Lookup,
  pub name: String,
  pub range: Range<usize>,
  pub resolved: Option<usize>,
  pub scope: usize,
}
