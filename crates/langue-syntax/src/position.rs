use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Position {
  pub(crate) column: usize,
  pub(crate) line: usize,
}

impl Position {
  #[must_use]
  pub fn column(self) -> usize {
    self.column
  }

  #[must_use]
  pub fn line(self) -> usize {
    self.line
  }

  #[must_use]
  pub fn new(text: &str, offset: usize) -> Self {
    let prefix = &text[..offset];

    let start = prefix.rfind('\n').map_or(0, |newline| newline + 1);

    Self {
      column: prefix[start..].chars().count() + 1,
      line: prefix.matches('\n').count() + 1,
    }
  }
}

impl Display for Position {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    write!(f, "{}:{}", self.line, self.column)
  }
}
