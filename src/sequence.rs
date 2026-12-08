use super::*;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Sequence {
  len: usize,
  terminals: [TerminalId; 2],
}

impl Sequence {
  pub(crate) fn as_slice(&self) -> &[TerminalId] {
    &self.terminals[..self.len]
  }

  pub(crate) fn complete(&self) -> bool {
    self.len == self.terminals.len()
      || self.as_slice().last() == Some(&TerminalId::END)
  }

  pub(crate) fn overlaps(&self, other: &Self) -> bool {
    self.as_slice().starts_with(other.as_slice())
      || other.as_slice().starts_with(self.as_slice())
  }

  pub(crate) fn push(mut self, terminal: TerminalId) -> Self {
    self.terminals[self.len] = terminal;
    self.len += 1;
    self
  }
}

impl Default for Sequence {
  fn default() -> Self {
    Self {
      len: 0,
      terminals: [TerminalId::END; 2],
    }
  }
}

impl Eq for Sequence {}

impl From<TerminalId> for Sequence {
  fn from(terminal: TerminalId) -> Self {
    Self::default().push(terminal)
  }
}

impl Ord for Sequence {
  fn cmp(&self, other: &Self) -> Ordering {
    self.as_slice().cmp(other.as_slice())
  }
}

impl PartialEq for Sequence {
  fn eq(&self, other: &Self) -> bool {
    self.as_slice() == other.as_slice()
  }
}

impl PartialOrd for Sequence {
  fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
    Some(self.cmp(other))
  }
}
