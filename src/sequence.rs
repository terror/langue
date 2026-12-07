use super::*;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Sequence<'src> {
  len: usize,
  terminals: [Terminal<'src>; 2],
}

impl<'src> Sequence<'src> {
  pub(crate) fn as_slice(&self) -> &[Terminal<'src>] {
    &self.terminals[..self.len]
  }

  pub(crate) fn complete(&self) -> bool {
    self.len == self.terminals.len()
      || self.as_slice().last() == Some(&Terminal::End)
  }

  pub(crate) fn overlaps(&self, other: &Self) -> bool {
    self.as_slice().starts_with(other.as_slice())
      || other.as_slice().starts_with(self.as_slice())
  }

  pub(crate) fn push(mut self, terminal: Terminal<'src>) -> Self {
    self.terminals[self.len] = terminal;
    self.len += 1;
    self
  }
}

impl Default for Sequence<'_> {
  fn default() -> Self {
    Self {
      len: 0,
      terminals: [Terminal::End; 2],
    }
  }
}

impl Display for Sequence<'_> {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    for (i, terminal) in self.as_slice().iter().enumerate() {
      if i > 0 {
        write!(f, " ")?;
      }

      write!(f, "{terminal}")?;
    }

    Ok(())
  }
}

impl Eq for Sequence<'_> {}

impl<'src> From<Terminal<'src>> for Sequence<'src> {
  fn from(terminal: Terminal<'src>) -> Self {
    Self::default().push(terminal)
  }
}

impl Ord for Sequence<'_> {
  fn cmp(&self, other: &Self) -> Ordering {
    self.as_slice().cmp(other.as_slice())
  }
}

impl PartialEq for Sequence<'_> {
  fn eq(&self, other: &Self) -> bool {
    self.as_slice() == other.as_slice()
  }
}

impl PartialOrd for Sequence<'_> {
  fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
    Some(self.cmp(other))
  }
}
