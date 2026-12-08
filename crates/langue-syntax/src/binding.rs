use super::*;

#[derive(Clone, Debug, PartialEq)]
pub enum Binding {
  Definition {
    field: Option<String>,
    kind: usize,
    placement: Option<Placement>,
  },
  Import,
  Reference {
    field: Option<String>,
    kinds: Vec<usize>,
    member: bool,
  },
}
