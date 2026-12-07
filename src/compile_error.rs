use super::*;

#[derive(Debug, PartialEq)]
pub(crate) struct CompileError<'src> {
  pub(crate) kind: CompileErrorKind,
  pub(crate) token: Token<'src>,
}

impl Display for CompileError<'_> {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    match &self.kind {
      CompileErrorKind::ExpectedKeyword { expected, found } => {
        let expected =
          List::or(expected.iter().map(|keyword| format!("`{keyword}`")));

        if *found == TokenKind::Identifier {
          write!(
            f,
            "expected keyword {expected}, but found identifier `{}`",
            self.token.lexeme(),
          )
        } else {
          write!(f, "expected keyword {expected}, but found {found}")
        }
      }
      CompileErrorKind::UnexpectedToken { expected, found } => {
        write!(f, "expected {}, but found {found}", List::or(expected))
      }
      CompileErrorKind::UnknownStartOfToken { start } => {
        write!(f, "unknown start of token '{start}'")
      }
      CompileErrorKind::UnterminatedLiteral => {
        write!(f, "unterminated literal")
      }
      CompileErrorKind::UnterminatedRegex => write!(f, "unterminated regex"),
    }
  }
}
