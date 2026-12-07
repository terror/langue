use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Token<'src> {
  pub(crate) kind: TokenKind,
  pub(crate) offset: usize,
  pub(crate) text: &'src str,
}

impl Token<'_> {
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

  pub(crate) fn is_keyword(self, keyword: &str) -> bool {
    self.kind == TokenKind::Ident && self.text == keyword
  }

  pub(crate) fn range(self) -> Range<usize> {
    self.offset..self.offset + self.text.len()
  }
}
