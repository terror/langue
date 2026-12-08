#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Occurrence {
  Definition,
  Reference,
}
