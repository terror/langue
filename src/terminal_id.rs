#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct TerminalId(u32);

impl TerminalId {
  pub(crate) const END: Self = Self(0);

  pub(crate) fn index(self) -> usize {
    usize::try_from(self.0).unwrap()
  }

  pub(crate) fn new(index: usize) -> Self {
    Self(u32::try_from(index).unwrap())
  }
}
