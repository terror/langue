use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum TokenKind {
  At,
  Colon,
  Comma,
  Comment,
  Equals,
  Error,
  Ident,
  LeftParen,
  Literal { terminated: bool },
  Number,
  Pipe,
  Plus,
  Question,
  Regex { terminated: bool },
  RightParen,
  Semicolon,
  Star,
  Whitespace,
}

impl Display for TokenKind {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    f.write_str(match self {
      Self::At => "`@`",
      Self::Colon => "`:`",
      Self::Comma => "`,`",
      Self::Comment => "comment",
      Self::Equals => "`=`",
      Self::Error => "error",
      Self::Ident => "identifier",
      Self::LeftParen => "`(`",
      Self::Literal { .. } => "literal",
      Self::Number => "number",
      Self::Pipe => "`|`",
      Self::Plus => "`+`",
      Self::Question => "`?`",
      Self::Regex { .. } => "regex",
      Self::RightParen => "`)`",
      Self::Semicolon => "`;`",
      Self::Star => "`*`",
      Self::Whitespace => "whitespace",
    })
  }
}
