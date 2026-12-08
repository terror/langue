#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct Shape {
  pub(crate) kind: usize,
  pub(crate) members: bool,
  pub(crate) path: Vec<String>,
  pub(crate) typed: Option<String>,
}
