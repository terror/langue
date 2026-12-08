use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Segment {
  pub input: Range<usize>,
  pub origin: Origin,
  pub output: Range<usize>,
}
