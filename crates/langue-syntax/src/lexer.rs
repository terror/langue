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
      '\u{feff}' if start == 0 => TokenKind::Whitespace,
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

  macro_rules! test {
    {
      name: $name:ident,
      text: $text:expr,
      tokens: ($($kind:ident $(: $lexeme:literal)?),* $(,)?) $(,)?
    } => {
      #[test]
      fn $name() {
        test($text, &[$((kind!($kind), lexeme!($kind $(, $lexeme)?)),)*]);
      }
    };
  }

  macro_rules! kind {
    (Literal) => {
      TokenKind::Literal { terminated: true }
    };
    (Regex) => {
      TokenKind::Regex { terminated: true }
    };
    (UnterminatedLiteral) => {
      TokenKind::Literal { terminated: false }
    };
    (UnterminatedRegex) => {
      TokenKind::Regex { terminated: false }
    };
    ($kind:ident) => {
      TokenKind::$kind
    };
  }

  macro_rules! lexeme {
    ($kind:ident, $lexeme:literal) => {
      $lexeme
    };
    (At) => {
      "@"
    };
    (Colon) => {
      ":"
    };
    (Comma) => {
      ","
    };
    (Equals) => {
      "="
    };
    (LeftParen) => {
      "("
    };
    (Pipe) => {
      "|"
    };
    (Plus) => {
      "+"
    };
    (Question) => {
      "?"
    };
    (RightParen) => {
      ")"
    };
    (Semicolon) => {
      ";"
    };
    (Star) => {
      "*"
    };
  }

  #[track_caller]
  fn test(text: &str, expected: &[(TokenKind, &str)]) {
    let mut offset = 0;

    let expected = expected
      .iter()
      .map(|&(kind, text)| {
        let token = Token { kind, offset, text };
        offset += text.len();
        token
      })
      .collect::<Vec<Token>>();

    assert_eq!(Lexer::new(text).collect::<Vec<Token>>(), expected);
  }

  test! {
    name: empty,
    text: "",
    tokens: (),
  }

  test! {
    name: punctuation,
    text: "@:,=(|+?);*",
    tokens: (
      At,
      Colon,
      Comma,
      Equals,
      LeftParen,
      Pipe,
      Plus,
      Question,
      RightParen,
      Semicolon,
      Star,
    ),
  }

  test! {
    name: ident,
    text: "_foo_bar1",
    tokens: (Ident:"_foo_bar1"),
  }

  test! {
    name: number,
    text: "123",
    tokens: (Number:"123"),
  }

  test! {
    name: whitespace,
    text: " \t\n",
    tokens: (Whitespace:" \t\n"),
  }

  test! {
    name: bom,
    text: "\u{feff}foo\u{feff}",
    tokens: (Whitespace:"\u{feff}", Ident:"foo", Error:"\u{feff}"),
  }

  test! {
    name: comment,
    text: "// foo\nbar",
    tokens: (Comment:"// foo", Whitespace:"\n", Ident:"bar"),
  }

  test! {
    name: literal,
    text: r"'foo\''",
    tokens: (Literal:r"'foo\''"),
  }

  test! {
    name: literal_unterminated_at_newline,
    text: "'foo\nbar",
    tokens: (UnterminatedLiteral:"'foo", Whitespace:"\n", Ident:"bar"),
  }

  test! {
    name: literal_unterminated_after_escape,
    text: "'\\\n",
    tokens: (UnterminatedLiteral:"'\\", Whitespace:"\n"),
  }

  test! {
    name: regex,
    text: r"/foo\/bar/",
    tokens: (Regex:r"/foo\/bar/"),
  }

  test! {
    name: regex_unterminated,
    text: "/foo",
    tokens: (UnterminatedRegex:"/foo"),
  }

  test! {
    name: unexpected_characters,
    text: "$é",
    tokens: (Error:"$", Error:"é"),
  }
}
