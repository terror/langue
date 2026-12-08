use super::*;

#[derive(Clone, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct GbnfConflict {
  pub(crate) direct: Vec<u8>,
  pub(crate) indirect: Vec<u8>,
  pub(crate) second: BTreeMap<usize, BTreeSet<u8>>,
}
