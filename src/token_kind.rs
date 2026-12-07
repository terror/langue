use super::*;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum TokenKind {
  Asterisk,
  At,
  Colon,
  Comma,
  Comment,
  Eof,
  Equals,
  Identifier,
  Literal,
  Number,
  ParenL,
  ParenR,
  Pipe,
  Plus,
  QuestionMark,
  Regex,
  Semicolon,
  Unspecified,
  Whitespace,
}

impl Display for TokenKind {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    f.write_str(match self {
      Self::Asterisk => "'*'",
      Self::At => "'@'",
      Self::Colon => "':'",
      Self::Comma => "','",
      Self::Comment => "comment",
      Self::Eof => "end of file",
      Self::Equals => "'='",
      Self::Identifier => "identifier",
      Self::Literal => "literal",
      Self::Number => "number",
      Self::ParenL => "'('",
      Self::ParenR => "')'",
      Self::Pipe => "'|'",
      Self::Plus => "'+'",
      Self::QuestionMark => "'?'",
      Self::Regex => "regex",
      Self::Semicolon => "';'",
      Self::Unspecified => "unspecified",
      Self::Whitespace => "whitespace",
    })
  }
}
