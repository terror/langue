use super::*;

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub(crate) enum Terminal<'src> {
  End,
  Immediate(&'src str),
  Token(&'src str),
}

impl Display for Terminal<'_> {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    match self {
      Self::End => write!(f, "end of file"),
      Self::Immediate(name) => write!(f, "{name} @immediate"),
      Self::Token(name) => write!(f, "{name}"),
    }
  }
}
