#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Binding {
  Definition { kind: usize, outer: bool },
  Import,
  Reference { kinds: Vec<usize> },
}
