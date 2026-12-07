use super::*;

pub(crate) struct Lexer<'src> {
  chars: Chars<'src>,
  next: Option<char>,
  src: &'src str,
  token_end: usize,
  token_start: usize,
  tokens: Vec<Token<'src>>,
}

impl<'src> Lexer<'src> {
  fn advance(&mut self) {
    if let Some(c) = self.next {
      self.token_end += c.len_utf8();
      self.next = self.chars.next();
    }
  }

  fn error(&self, kind: CompileErrorKind) -> CompileError<'src> {
    let length = match kind {
      CompileErrorKind::UnterminatedLiteral
      | CompileErrorKind::UnterminatedRegex => 1,
      _ => self.token_end - self.token_start,
    };

    Token {
      kind: TokenKind::Unspecified,
      length,
      offset: self.token_start,
      src: self.src,
    }
    .error(kind)
  }

  fn is_identifier_continue(c: char) -> bool {
    Self::is_identifier_start(c) || c.is_ascii_digit()
  }

  fn is_identifier_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_'
  }

  pub(crate) fn lex(src: &'src str) -> CompileResult<'src, Vec<Token<'src>>> {
    let mut chars = src.chars();
    let next = chars.next();

    let mut lexer = Self {
      chars,
      next,
      src,
      token_end: 0,
      token_start: 0,
      tokens: Vec::new(),
    };

    while let Some(start) = lexer.next {
      lexer.lex_normal(start)?;
    }

    lexer.token(TokenKind::Eof);

    Ok(lexer.tokens)
  }

  fn lex_comment(&mut self) {
    while self.next.is_some_and(|c| c != '\n') {
      self.advance();
    }

    self.token(TokenKind::Comment);
  }

  fn lex_delimited(
    &mut self,
    delimiter: char,
    kind: TokenKind,
    unterminated: CompileErrorKind,
  ) -> CompileResult<'src> {
    self.advance();

    loop {
      match self.next {
        Some('\n') | None => return Err(self.error(unterminated)),
        Some(c) if c == delimiter => {
          self.advance();
          break;
        }
        Some('\\') => {
          self.advance();

          if self.next != Some('\n') {
            self.advance();
          }
        }
        Some(_) => self.advance(),
      }
    }

    self.token(kind);

    Ok(())
  }

  fn lex_identifier(&mut self) {
    while self.next.is_some_and(Self::is_identifier_continue) {
      self.advance();
    }

    self.token(TokenKind::Identifier);
  }

  fn lex_normal(&mut self, start: char) -> CompileResult<'src> {
    match start {
      '\'' => self.lex_delimited(
        '\'',
        TokenKind::Literal,
        CompileErrorKind::UnterminatedLiteral,
      )?,
      '(' => self.lex_single(TokenKind::ParenL),
      ')' => self.lex_single(TokenKind::ParenR),
      '*' => self.lex_single(TokenKind::Asterisk),
      '+' => self.lex_single(TokenKind::Plus),
      ',' => self.lex_single(TokenKind::Comma),
      '/' if self.rest_starts_with("//") => self.lex_comment(),
      '/' => self.lex_delimited(
        '/',
        TokenKind::Regex,
        CompileErrorKind::UnterminatedRegex,
      )?,
      ':' => self.lex_single(TokenKind::Colon),
      ';' => self.lex_single(TokenKind::Semicolon),
      '=' => self.lex_single(TokenKind::Equals),
      '?' => self.lex_single(TokenKind::QuestionMark),
      '@' => self.lex_single(TokenKind::At),
      '|' => self.lex_single(TokenKind::Pipe),
      _ if Self::is_identifier_start(start) => self.lex_identifier(),
      _ if start.is_ascii_digit() => self.lex_number(),
      _ if start.is_whitespace() => self.lex_whitespace(),
      _ => {
        self.advance();
        return Err(
          self.error(CompileErrorKind::UnknownStartOfToken { start }),
        );
      }
    }

    Ok(())
  }

  fn lex_number(&mut self) {
    while self.next.is_some_and(|c| c.is_ascii_digit()) {
      self.advance();
    }

    self.token(TokenKind::Number);
  }

  fn lex_single(&mut self, kind: TokenKind) {
    self.advance();
    self.token(kind);
  }

  fn lex_whitespace(&mut self) {
    while self.next.is_some_and(char::is_whitespace) {
      self.advance();
    }

    self.token(TokenKind::Whitespace);
  }

  fn rest_starts_with(&self, prefix: &str) -> bool {
    self.src[self.token_end..].starts_with(prefix)
  }

  fn token(&mut self, kind: TokenKind) {
    self.tokens.push(Token {
      kind,
      length: self.token_end - self.token_start,
      offset: self.token_start,
      src: self.src,
    });

    self.token_start = self.token_end;
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    CompileErrorKind::{
      UnknownStartOfToken, UnterminatedLiteral, UnterminatedRegex,
    },
    pretty_assertions::assert_eq,
  };

  macro_rules! test {
    {
      name: $name:ident,
      text: $text:expr,
      tokens: ($($kind:ident $(: $lexeme:literal)?),* $(,)?)$(,)?
    } => {
      #[test]
      fn $name() {
        test(
          $text,
          &[$(TokenKind::$kind,)* TokenKind::Eof],
          &[$(lexeme!($kind $(, $lexeme)?),)* ""],
        );
      }
    };
  }

  macro_rules! lexeme {
    {
      $kind:ident, $lexeme:literal
    } => {
      $lexeme
    };
    {
      $kind:ident
    } => {
      default_lexeme(TokenKind::$kind)
    };
  }

  macro_rules! error {
    {
      name: $name:ident,
      input: $input:expr,
      offset: $offset:expr,
      width: $width:expr,
      kind: $kind:expr$(,)?
    } => {
      #[test]
      fn $name() {
        error($input, $offset, $width, $kind);
      }
    };
  }

  #[track_caller]
  fn test(text: &str, kinds: &[TokenKind], lexemes: &[&str]) {
    let tokens = Lexer::lex(text).unwrap();

    assert_eq!(
      tokens
        .iter()
        .map(|token| token.kind)
        .collect::<Vec<TokenKind>>(),
      kinds,
    );

    assert_eq!(
      tokens.iter().map(Token::lexeme).collect::<Vec<&str>>(),
      lexemes,
    );

    assert_eq!(lexemes.concat(), text);

    let mut offset = 0;

    for token in tokens {
      assert_eq!(token.offset, offset);
      offset += token.length;
    }
  }

  fn default_lexeme(kind: TokenKind) -> &'static str {
    match kind {
      TokenKind::Asterisk => "*",
      TokenKind::At => "@",
      TokenKind::Colon => ":",
      TokenKind::Comma => ",",
      TokenKind::Eof => "",
      TokenKind::Equals => "=",
      TokenKind::ParenL => "(",
      TokenKind::ParenR => ")",
      TokenKind::Pipe => "|",
      TokenKind::Plus => "+",
      TokenKind::QuestionMark => "?",
      TokenKind::Semicolon => ";",
      TokenKind::Whitespace => " ",
      TokenKind::Comment
      | TokenKind::Identifier
      | TokenKind::Literal
      | TokenKind::Number
      | TokenKind::Regex
      | TokenKind::Unspecified => {
        panic!("token {kind:?} has no default lexeme")
      }
    }
  }

  #[track_caller]
  fn error(src: &str, offset: usize, length: usize, kind: CompileErrorKind) {
    assert_eq!(
      Lexer::lex(src).unwrap_err(),
      CompileError {
        kind,
        token: Token {
          kind: TokenKind::Unspecified,
          length,
          offset,
          src,
        },
      },
    );
  }

  test! {
    name: empty,
    text: "",
    tokens: (),
  }

  test! {
    name: punctuation,
    text: "*@:,=()|+?;",
    tokens: (
      Asterisk,
      At,
      Colon,
      Comma,
      Equals,
      ParenL,
      ParenR,
      Pipe,
      Plus,
      QuestionMark,
      Semicolon,
    ),
  }

  test! {
    name: identifier,
    text: "_foo_bar1",
    tokens: (Identifier:"_foo_bar1"),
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
    name: comment,
    text: "// foo\nbar",
    tokens: (Comment:"// foo", Whitespace:"\n", Identifier:"bar"),
  }

  test! {
    name: literal,
    text: "'foo'",
    tokens: (Literal:"'foo'"),
  }

  test! {
    name: literal_escape,
    text: r"'\''",
    tokens: (Literal:r"'\''"),
  }

  test! {
    name: regex,
    text: "/foo/",
    tokens: (Regex:"/foo/"),
  }

  test! {
    name: regex_escape,
    text: r"/foo\/bar/",
    tokens: (Regex:r"/foo\/bar/"),
  }

  test! {
    name: declaration,
    text: "token foo = /bar/;",
    tokens: (
      Identifier:"token",
      Whitespace,
      Identifier:"foo",
      Whitespace,
      Equals,
      Whitespace,
      Regex:"/bar/",
      Semicolon,
    ),
  }

  error! {
    name: unknown_start_of_token,
    input: "$",
    offset: 0,
    width: 1,
    kind: UnknownStartOfToken { start: '$' },
  }

  error! {
    name: unknown_start_of_token_multibyte,
    input: "foo é",
    offset: 4,
    width: 2,
    kind: UnknownStartOfToken { start: 'é' },
  }

  error! {
    name: unterminated_literal,
    input: "foo 'bar",
    offset: 4,
    width: 1,
    kind: UnterminatedLiteral,
  }

  error! {
    name: unterminated_literal_newline,
    input: "'foo\n'",
    offset: 0,
    width: 1,
    kind: UnterminatedLiteral,
  }

  error! {
    name: unterminated_literal_escaped_newline,
    input: "'\\\n'",
    offset: 0,
    width: 1,
    kind: UnterminatedLiteral,
  }

  error! {
    name: unterminated_regex,
    input: "/foo",
    offset: 0,
    width: 1,
    kind: UnterminatedRegex,
  }
}
