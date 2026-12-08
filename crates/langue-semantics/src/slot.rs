#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Slot {
  Pending,
  Resolved(Option<usize>),
  Resolving,
}
