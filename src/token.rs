use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Token<'src> {
  pub(crate) kind: TokenKind,
  pub(crate) length: usize,
  pub(crate) offset: usize,
  pub(crate) src: &'src str,
}

impl<'src> Token<'src> {
  pub(crate) fn error(self, kind: CompileErrorKind) -> CompileError<'src> {
    CompileError { kind, token: self }
  }

  pub(crate) fn lexeme(&self) -> &'src str {
    &self.src[self.offset..self.offset + self.length]
  }
}
