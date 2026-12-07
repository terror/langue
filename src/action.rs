#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Action {
  Pop,
  Push(usize),
}
