use super::*;

pub(crate) struct Parser<'src> {
  diagnostics: Vec<Diagnostic>,
  end: usize,
  position: usize,
  tokens: Vec<Token<'src>>,
}

impl<'src> Parser<'src> {
  fn at_item(&self) -> bool {
    self.peek().is_some_and(|token| {
      token.is_keyword("kind")
        || token.is_keyword("token")
        || token.is_keyword("trivia")
    })
  }

  fn error(&mut self, expected: impl Display) {
    let (found, range) = match self.peek() {
      Some(token) => (format!("`{}`", token.text), token.range()),
      None => ("end of file".into(), self.end..self.end),
    };

    self.diagnostics.push(Diagnostic {
      message: format!("expected {expected}, found {found}"),
      range,
    });
  }

  fn expect(&mut self, kind: TokenKind) -> Option<Token<'src>> {
    self.expect_with(kind, |token| token.kind == kind)
  }

  fn expect_with(
    &mut self,
    expected: impl Display,
    predicate: impl Fn(Token) -> bool,
  ) -> Option<Token<'src>> {
    match self.peek() {
      Some(token) if predicate(token) => {
        self.position += 1;
        Some(token)
      }
      _ => {
        self.error(expected);
        None
      }
    }
  }

  fn file(&mut self) {
    if self.header().is_none() {
      self.recover();
    }

    while self.peek().is_some() {
      if self.item().is_none() {
        self.recover();
      }
    }
  }

  fn header(&mut self) -> Option<()> {
    self.expect_with("`grammar`", |token| token.is_keyword("grammar"))?;
    self.expect(TokenKind::Ident)?;
    self.expect(TokenKind::Semicolon)?;
    Some(())
  }

  fn item(&mut self) -> Option<()> {
    let token = self.peek()?;

    if token.is_keyword("kind") {
      self.kind_declaration()
    } else if token.is_keyword("token") || token.is_keyword("trivia") {
      self.token_declaration()
    } else {
      self.error("item");
      None
    }
  }

  fn kind_declaration(&mut self) -> Option<()> {
    self.position += 1;

    self.expect(TokenKind::Ident)?;
    self.expect(TokenKind::Colon)?;

    self.expect_with("`hoisted` or `sequential`", |token| {
      token.is_keyword("hoisted") || token.is_keyword("sequential")
    })?;

    self.expect(TokenKind::Semicolon)?;

    Some(())
  }

  pub(crate) fn parse(source: &'src str) -> Vec<Diagnostic> {
    let tokens = Lexer::new(source).collect::<Vec<Token>>();

    let mut parser = Self {
      diagnostics: tokens
        .iter()
        .copied()
        .filter_map(Token::diagnostic)
        .collect(),
      end: source.len(),
      position: 0,
      tokens: tokens
        .into_iter()
        .filter(|token| {
          !matches!(
            token.kind,
            TokenKind::Comment | TokenKind::Error | TokenKind::Whitespace
          )
        })
        .collect(),
    };

    parser.file();

    parser.diagnostics
  }

  fn peek(&self) -> Option<Token<'src>> {
    self.tokens.get(self.position).copied()
  }

  fn recover(&mut self) {
    while let Some(token) = self.peek() {
      if self.at_item() {
        break;
      }

      self.position += 1;

      if token.kind == TokenKind::Semicolon {
        break;
      }
    }
  }

  fn token_declaration(&mut self) -> Option<()> {
    self.position += 1;

    self.expect(TokenKind::Ident)?;
    self.expect(TokenKind::Equals)?;

    let regex = self.expect_with("regex", |token| {
      matches!(token.kind, TokenKind::Regex { .. })
    })?;

    if regex.kind == (TokenKind::Regex { terminated: false }) {
      return None;
    }

    self.expect(TokenKind::Semicolon)?;

    Some(())
  }
}

#[cfg(test)]
mod tests {
  use {super::*, indoc::indoc, pretty_assertions::assert_eq};

  #[test]
  fn parse() {
    #[track_caller]
    fn case(source: &str, expected: &[(&str, Range<usize>)]) {
      assert_eq!(
        Parser::parse(source),
        expected
          .iter()
          .map(|(message, range)| Diagnostic {
            message: (*message).into(),
            range: range.clone(),
          })
          .collect::<Vec<Diagnostic>>(),
      );
    }

    case(
      indoc! {"
        // foo
        grammar bar;
        kind baz: hoisted;
        kind qux: sequential;
        token quux = /corge/;
        trivia grault = /garply/;
      "},
      &[],
    );

    case("", &[("expected `grammar`, found end of file", 0..0)]);

    case(
      "token foo = /bar/;",
      &[("expected `grammar`, found `token`", 0..5)],
    );

    case("grammar ;", &[("expected identifier, found `;`", 8..9)]);

    case(
      indoc! {"
        grammar foo;
        token bar = /baz/
        token qux = /quux/;
      "},
      &[("expected `;`, found `token`", 31..36)],
    );

    case(
      "grammar foo; token bar /baz/;",
      &[("expected `=`, found `/baz/`", 23..28)],
    );

    case(
      "grammar foo; token bar = baz;",
      &[("expected regex, found `baz`", 25..28)],
    );

    case(
      "grammar foo; kind bar: baz;",
      &[("expected `hoisted` or `sequential`, found `baz`", 23..26)],
    );

    case(
      "grammar foo; bar kind baz: hoisted;",
      &[("expected item, found `bar`", 13..16)],
    );

    case(
      "grammar foo; bar baz; token qux = /quux/;",
      &[("expected item, found `bar`", 13..16)],
    );

    case(
      indoc! {"
        grammar foo;
        token bar = /baz;
        token qux = /quux/;
      "},
      &[("unterminated regex", 25..30)],
    );

    case("grammar foo; $", &[("unexpected character `$`", 13..14)]);

    case(
      "grammar foo; 'bar",
      &[
        ("unterminated literal", 13..17),
        ("expected item, found `'bar`", 13..17),
      ],
    );
  }
}
