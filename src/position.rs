#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Position {
  After(Option<usize>),
  Found { index: Option<usize>, many: bool },
}
