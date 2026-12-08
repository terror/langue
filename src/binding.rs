use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Binding {
  Definition {
    kind: usize,
    placement: Option<Placement>,
  },
  Import,
  Reference {
    kinds: Vec<usize>,
    member: bool,
  },
}
