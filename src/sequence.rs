use super::*;

#[derive(Clone, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct Sequence<'src>(pub(crate) Vec<Terminal<'src>>);

impl Sequence<'_> {
  pub(crate) fn complete(&self) -> bool {
    self.0.len() >= 2 || self.0.last() == Some(&Terminal::End)
  }

  pub(crate) fn concat(&self, suffix: &Self) -> Self {
    Self(self.0.iter().chain(&suffix.0).take(2).copied().collect())
  }

  pub(crate) fn overlaps(&self, other: &Self) -> bool {
    self.0.starts_with(&other.0) || other.0.starts_with(&self.0)
  }
}

impl<'src> From<Terminal<'src>> for Sequence<'src> {
  fn from(terminal: Terminal<'src>) -> Self {
    Self(vec![terminal])
  }
}

impl Display for Sequence<'_> {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    for (i, terminal) in self.0.iter().enumerate() {
      if i > 0 {
        write!(f, " ")?;
      }

      write!(f, "{terminal}")?;
    }

    Ok(())
  }
}
