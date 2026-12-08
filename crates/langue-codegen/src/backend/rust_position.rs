#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum RustPosition {
  After(Option<usize>),
  Found { index: Option<usize>, many: bool },
}
