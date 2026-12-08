use super::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Target {
  pub(crate) file: usize,
  pub(crate) range: Range<usize>,
}
