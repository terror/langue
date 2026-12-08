use super::*;

#[derive(Clone, Debug)]
pub(crate) struct File<P, T> {
  pub(crate) imports: BTreeSet<P>,
  pub(crate) path: P,
  pub(crate) shapes: BTreeSet<Shape>,
  pub(crate) unit: T,
}
