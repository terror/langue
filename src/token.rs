use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Token<'src> {
  pub(crate) kind: TokenKind,
  pub(crate) offset: usize,
  pub(crate) text: &'src str,
}

impl<'src> Token<'src> {
  pub(crate) fn diagnostic(self) -> Option<Diagnostic> {
    let message = match self.kind {
      TokenKind::Error => format!("unexpected character `{}`", self.text),
      TokenKind::Literal { terminated: false } => "unterminated literal".into(),
      TokenKind::Regex { terminated: false } => "unterminated regex".into(),
      _ => return None,
    };

    Some(Diagnostic {
      message,
      range: self.range(),
    })
  }

  pub(crate) fn keyword(self) -> Option<&'src str> {
    (self.kind == TokenKind::Ident).then_some(self.text)
  }

  pub(crate) fn range(self) -> Range<usize> {
    self.offset..self.offset + self.text.len()
  }
}
