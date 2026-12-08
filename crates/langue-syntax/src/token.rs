use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Token<'src> {
  pub kind: TokenKind,
  pub(crate) offset: usize,
  pub text: &'src str,
}

impl<'src> Token<'src> {
  #[must_use]
  pub fn contents(self) -> &'src str {
    &self.text[1..self.text.len() - 1]
  }

  pub(crate) fn diagnostic(self) -> Option<Diagnostic> {
    let message = match self.kind {
      TokenKind::Error => format!("unexpected character `{}`", self.text),
      TokenKind::Literal { terminated: false } => "unterminated literal".into(),
      TokenKind::Regex { terminated: false } => "unterminated regex".into(),
      _ => return None,
    };

    Some(Diagnostic::new(message, self.range()))
  }

  pub(crate) fn ident(self) -> Option<&'src str> {
    (self.kind == TokenKind::Ident).then_some(self.text)
  }

  #[must_use]
  pub fn range(self) -> Range<usize> {
    self.offset..self.offset + self.text.len()
  }

  #[must_use]
  pub fn unescape(self) -> String {
    let mut unescaped = String::new();

    let mut characters = self.contents().chars();

    while let Some(character) = characters.next() {
      unescaped.push(if character == '\\' {
        characters.next().unwrap_or(character)
      } else {
        character
      });
    }

    unescaped
  }
}
