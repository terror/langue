use super::*;

#[derive(Debug, PartialEq)]
pub struct Match {
  pub bindings: BTreeMap<String, Range<usize>>,
  pub range: Range<usize>,
}
