use super::*;

#[derive(Debug)]
pub(crate) struct Scope {
  pub(crate) parent: Option<usize>,
  pub(crate) range: Range<usize>,
}
