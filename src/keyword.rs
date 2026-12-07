use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Keyword {
  Grammar,
  Token,
  Trivia,
}

impl Keyword {
  pub(crate) fn lexeme(self) -> &'static str {
    match self {
      Self::Grammar => "grammar",
      Self::Token => "token",
      Self::Trivia => "trivia",
    }
  }
}

impl Display for Keyword {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    f.write_str(self.lexeme())
  }
}

impl PartialEq<&str> for Keyword {
  fn eq(&self, other: &&str) -> bool {
    self.lexeme() == *other
  }
}
