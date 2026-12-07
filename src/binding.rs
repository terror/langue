#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Binding {
  Definition { kind: usize, outer: bool },
  Reference { kinds: Vec<usize> },
}
