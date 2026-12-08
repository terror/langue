use super::*;

#[derive(Clone, Debug)]
pub(crate) struct File<P, T> {
  pub(crate) exports: BTreeSet<(String, usize)>,
  pub(crate) imports: BTreeSet<P>,
  pub(crate) path: P,
  pub(crate) unit: T,
}
