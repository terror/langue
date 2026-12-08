use super::*;

pub(crate) struct Substitution {
  pub(crate) captures: Vec<Range<usize>>,
  pub(crate) input: Range<usize>,
  pub(crate) replacement: Range<usize>,
}
