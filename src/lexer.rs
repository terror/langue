use super::*;

pub(crate) struct Lexer<'src> {
  position: usize,
  source: &'src str,
}

impl<'src> Lexer<'src> {
  fn advance(&mut self) -> Option<char> {
    let c = self.peek()?;
    self.position += c.len_utf8();
    Some(c)
  }

  fn advance_while(&mut self, predicate: impl Fn(char) -> bool) {
    while self.peek().is_some_and(&predicate) {
      self.advance();
    }
  }

  fn delimited(&mut self, delimiter: char) -> bool {
    while let Some(c) = self.peek() {
      if c == '\n' {
        break;
      }

      self.advance();

      if c == delimiter {
        return true;
      }

      if c == '\\' && self.peek().is_some_and(|c| c != '\n') {
        self.advance();
      }
    }

    false
  }

  pub(crate) fn new(source: &'src str) -> Self {
    Self {
      position: 0,
      source,
    }
  }

  fn peek(&self) -> Option<char> {
    self.source[self.position..].chars().next()
  }
}

impl<'src> Iterator for Lexer<'src> {
  type Item = Token<'src>;

  fn next(&mut self) -> Option<Self::Item> {
    let start = self.position;

    let kind = match self.advance()? {
      '@' => TokenKind::At,
      ':' => TokenKind::Colon,
      ',' => TokenKind::Comma,
      '=' => TokenKind::Equals,
      '(' => TokenKind::LeftParen,
      '|' => TokenKind::Pipe,
      '+' => TokenKind::Plus,
      '?' => TokenKind::Question,
      ')' => TokenKind::RightParen,
      ';' => TokenKind::Semicolon,
      '*' => TokenKind::Star,
      '\'' => TokenKind::Literal {
        terminated: self.delimited('\''),
      },
      '/' if self.peek() == Some('/') => {
        self.advance_while(|c| c != '\n');
        TokenKind::Comment
      }
      '/' => TokenKind::Regex {
        terminated: self.delimited('/'),
      },
      c if c.is_ascii_alphabetic() || c == '_' => {
        self.advance_while(|c| c.is_ascii_alphanumeric() || c == '_');
        TokenKind::Ident
      }
      c if c.is_ascii_digit() => {
        self.advance_while(|c| c.is_ascii_digit());
        TokenKind::Number
      }
      c if c.is_whitespace() => {
        self.advance_while(char::is_whitespace);
        TokenKind::Whitespace
      }
      _ => TokenKind::Error,
    };

    Some(Token {
      kind,
      offset: start,
      text: &self.source[start..self.position],
    })
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn lex() {
    #[track_caller]
    fn case(source: &str, expected: &[(TokenKind, &str)]) {
      let mut offset = 0;

      let expected = expected
        .iter()
        .map(|&(kind, text)| {
          let token = Token { kind, offset, text };
          offset += text.len();
          token
        })
        .collect::<Vec<Token>>();

      assert_eq!(Lexer::new(source).collect::<Vec<Token>>(), expected);
    }

    case("", &[]);

    case(
      "@:,=(|+?);*",
      &[
        (TokenKind::At, "@"),
        (TokenKind::Colon, ":"),
        (TokenKind::Comma, ","),
        (TokenKind::Equals, "="),
        (TokenKind::LeftParen, "("),
        (TokenKind::Pipe, "|"),
        (TokenKind::Plus, "+"),
        (TokenKind::Question, "?"),
        (TokenKind::RightParen, ")"),
        (TokenKind::Semicolon, ";"),
        (TokenKind::Star, "*"),
      ],
    );

    case("_foo_bar1", &[(TokenKind::Ident, "_foo_bar1")]);

    case("123", &[(TokenKind::Number, "123")]);

    case(" \t\n", &[(TokenKind::Whitespace, " \t\n")]);

    case(
      "// foo\nbar",
      &[
        (TokenKind::Comment, "// foo"),
        (TokenKind::Whitespace, "\n"),
        (TokenKind::Ident, "bar"),
      ],
    );

    case(
      r"'foo\''",
      &[(TokenKind::Literal { terminated: true }, r"'foo\''")],
    );

    case(
      "'foo\nbar",
      &[
        (TokenKind::Literal { terminated: false }, "'foo"),
        (TokenKind::Whitespace, "\n"),
        (TokenKind::Ident, "bar"),
      ],
    );

    case(
      "'\\\n",
      &[
        (TokenKind::Literal { terminated: false }, "'\\"),
        (TokenKind::Whitespace, "\n"),
      ],
    );

    case(
      r"/foo\/bar/",
      &[(TokenKind::Regex { terminated: true }, r"/foo\/bar/")],
    );

    case("/foo", &[(TokenKind::Regex { terminated: false }, "/foo")]);

    case("$é", &[(TokenKind::Error, "$"), (TokenKind::Error, "é")]);
  }
}
