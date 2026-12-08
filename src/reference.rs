use super::*;

#[derive(Clone, Debug)]
pub(crate) struct Reference {
  pub(crate) builtin: Option<usize>,
  pub(crate) kinds: Vec<usize>,
  pub(crate) lookup: Lookup,
  pub(crate) name: String,
  pub(crate) range: Range<usize>,
  pub(crate) resolved: Option<usize>,
  pub(crate) scope: usize,
}
