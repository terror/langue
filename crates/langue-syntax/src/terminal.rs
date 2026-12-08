use super::*;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum Terminal<'src> {
  End,
  Token(&'src str),
}

impl Display for Terminal<'_> {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    match self {
      Self::End => write!(f, "end of file"),
      Self::Token(name) => write!(f, "{name}"),
    }
  }
}
