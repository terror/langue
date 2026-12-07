use super::*;

#[derive(Debug, PartialEq)]
pub(crate) enum CompileErrorKind {
  ExpectedKeyword {
    expected: Vec<Keyword>,
    found: TokenKind,
  },
  UnexpectedToken {
    expected: Vec<TokenKind>,
    found: TokenKind,
  },
  UnknownStartOfToken {
    start: char,
  },
  UnterminatedLiteral,
  UnterminatedRegex,
}
