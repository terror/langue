use super::*;

#[derive(Debug)]
pub(crate) struct Reference {
  pub(crate) kinds: Vec<usize>,
  pub(crate) name: String,
  pub(crate) range: Range<usize>,
  pub(crate) resolved: Option<usize>,
  pub(crate) scope: usize,
}
