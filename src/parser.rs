use super::*;

pub(crate) struct Parser<'src> {
  errors: Vec<CompileError<'src>>,
  expected_tokens: BTreeSet<TokenKind>,
  next_token: usize,
  tokens: Vec<Token<'src>>,
}

impl<'src> Parser<'src> {
  fn accept(&mut self, kind: TokenKind) -> Option<Token<'src>> {
    if self.next_is(kind) {
      Some(self.advance())
    } else {
      None
    }
  }

  fn advance(&mut self) -> Token<'src> {
    self.expected_tokens.clear();

    let token = self.next();

    if token.kind != TokenKind::Eof {
      self.next_token += 1;
    }

    token
  }

  fn expect(&mut self, kind: TokenKind) -> CompileResult<'src, Token<'src>> {
    self.accept(kind).ok_or_else(|| self.unexpected_token())
  }

  fn expect_keyword(
    &mut self,
    keyword: Keyword,
  ) -> CompileResult<'src, Token<'src>> {
    if self.next_is_keyword(keyword) {
      Ok(self.advance())
    } else {
      Err(self.expected_keyword(&[keyword]))
    }
  }

  fn expected_keyword(&self, expected: &[Keyword]) -> CompileError<'src> {
    let found = self.next();

    found.error(CompileErrorKind::ExpectedKeyword {
      expected: expected.to_vec(),
      found: found.kind,
    })
  }

  fn next(&self) -> Token<'src> {
    self.tokens[self.next_token]
  }

  fn next_is(&mut self, kind: TokenKind) -> bool {
    self.expected_tokens.insert(kind);
    self.next().kind == kind
  }

  fn next_is_item(&self) -> bool {
    self.next_is_keyword(Keyword::Token)
      || self.next_is_keyword(Keyword::Trivia)
  }

  fn next_is_keyword(&self, keyword: Keyword) -> bool {
    let next = self.next();
    next.kind == TokenKind::Identifier && keyword == next.lexeme()
  }

  pub(crate) fn parse(tokens: &[Token<'src>]) -> Vec<CompileError<'src>> {
    let mut parser = Self {
      errors: Vec::new(),
      expected_tokens: BTreeSet::new(),
      next_token: 0,
      tokens: tokens
        .iter()
        .copied()
        .filter(|token| {
          !matches!(token.kind, TokenKind::Comment | TokenKind::Whitespace)
        })
        .collect(),
    };

    parser.parse_file();

    parser.errors
  }

  fn parse_declaration(&mut self) -> CompileResult<'src> {
    self.advance();
    self.expect(TokenKind::Identifier)?;
    self.expect(TokenKind::Equals)?;
    self.expect(TokenKind::Regex)?;
    self.expect(TokenKind::Semicolon)?;
    Ok(())
  }

  fn parse_file(&mut self) {
    if let Err(error) = self.parse_header() {
      self.errors.push(error);
      self.recover();
    }

    while self.next().kind != TokenKind::Eof {
      if let Err(error) = self.parse_item() {
        self.errors.push(error);
        self.recover();
      }
    }
  }

  fn parse_header(&mut self) -> CompileResult<'src> {
    self.expect_keyword(Keyword::Grammar)?;
    self.expect(TokenKind::Identifier)?;
    self.expect(TokenKind::Semicolon)?;
    Ok(())
  }

  fn parse_item(&mut self) -> CompileResult<'src> {
    if self.next_is_item() {
      self.parse_declaration()
    } else {
      Err(self.expected_keyword(&[Keyword::Token, Keyword::Trivia]))
    }
  }

  fn recover(&mut self) {
    while self.next().kind != TokenKind::Eof && !self.next_is_item() {
      if self.advance().kind == TokenKind::Semicolon {
        break;
      }
    }
  }

  fn unexpected_token(&self) -> CompileError<'src> {
    let found = self.next();

    found.error(CompileErrorKind::UnexpectedToken {
      expected: self.expected_tokens.iter().copied().collect(),
      found: found.kind,
    })
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    CompileErrorKind::{ExpectedKeyword, UnexpectedToken},
    indoc::indoc,
    pretty_assertions::assert_eq,
  };

  macro_rules! test {
    {
      name: $name:ident,
      text: $text:expr$(,)?
    } => {
      #[test]
      fn $name() {
        test($text);
      }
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
  fn test(text: &str) {
    let tokens = Lexer::lex(text).unwrap();
    assert_eq!(Parser::parse(&tokens), Vec::new());
  }

  #[track_caller]
  fn error(src: &str, offset: usize, length: usize, kind: CompileErrorKind) {
    let tokens = Lexer::lex(src).unwrap();

    let errors = Parser::parse(&tokens);

    let [have] = errors.as_slice() else {
      panic!("expected one error, but found {errors:?}");
    };

    assert_eq!(
      *have,
      CompileError {
        kind,
        token: Token {
          kind: have.token.kind,
          length,
          offset,
          src,
        },
      },
    );
  }

  test! {
    name: header,
    text: "grammar foo;",
  }

  test! {
    name: declarations,
    text: indoc! {"
      // foo
      grammar bar;
      token baz = /qux/;
      trivia quux = /corge/;
    "},
  }

  error! {
    name: empty,
    input: "",
    offset: 0,
    width: 0,
    kind: ExpectedKeyword {
      expected: vec![Keyword::Grammar],
      found: TokenKind::Eof,
    },
  }

  error! {
    name: missing_header,
    input: "token foo = /bar/;",
    offset: 0,
    width: 5,
    kind: ExpectedKeyword {
      expected: vec![Keyword::Grammar],
      found: TokenKind::Identifier,
    },
  }

  error! {
    name: missing_grammar_name,
    input: "grammar ;",
    offset: 8,
    width: 1,
    kind: UnexpectedToken {
      expected: vec![TokenKind::Identifier],
      found: TokenKind::Semicolon,
    },
  }

  error! {
    name: missing_semicolon,
    input: indoc! {"
      grammar foo;
      token bar = /baz/
      token qux = /quux/;
    "},
    offset: 31,
    width: 5,
    kind: UnexpectedToken {
      expected: vec![TokenKind::Semicolon],
      found: TokenKind::Identifier,
    },
  }

  error! {
    name: missing_equals,
    input: "grammar foo; token bar /baz/;",
    offset: 23,
    width: 5,
    kind: UnexpectedToken {
      expected: vec![TokenKind::Equals],
      found: TokenKind::Regex,
    },
  }

  error! {
    name: missing_regex,
    input: "grammar foo; token bar = baz;",
    offset: 25,
    width: 3,
    kind: UnexpectedToken {
      expected: vec![TokenKind::Regex],
      found: TokenKind::Identifier,
    },
  }

  error! {
    name: unexpected_item,
    input: "grammar foo; bar; token baz = /qux/;",
    offset: 13,
    width: 3,
    kind: ExpectedKeyword {
      expected: vec![Keyword::Token, Keyword::Trivia],
      found: TokenKind::Identifier,
    },
  }
}
