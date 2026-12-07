use super::*;

pub(crate) struct Parser<'src> {
  alternative_annotations: Vec<Annotation<'src>>,
  diagnostics: Vec<Diagnostic>,
  end: usize,
  grammar: Grammar<'src>,
  position: usize,
  tokens: Vec<Token<'src>>,
}

impl<'src> Parser<'src> {
  fn accept(&mut self, kind: TokenKind) -> bool {
    let accepted = self.peek().is_some_and(|token| token.kind == kind);

    if accepted {
      self.position += 1;
    }

    accepted
  }

  fn alternative(&mut self) -> Option<Alternative<'src>> {
    self.alternative_annotations.clear();

    let label = if self.at_label() {
      let label = self.peek();
      self.position += 2;
      label
    } else {
      None
    };

    let expression = self.sequence()?;

    Some(Alternative {
      annotations: mem::take(&mut self.alternative_annotations),
      expression,
      label,
    })
  }

  fn alternatives(&mut self) -> Option<Vec<Alternative<'src>>> {
    self.accept(TokenKind::Pipe);

    let mut alternatives = vec![self.alternative()?];

    while self.accept(TokenKind::Pipe) {
      alternatives.push(self.alternative()?);
    }

    Some(alternatives)
  }

  fn annotation_argument(&mut self) -> Option<Vec<Token<'src>>> {
    let mut atoms = vec![self.annotation_atom()?];

    while self.accept(TokenKind::Pipe) {
      atoms.push(self.annotation_atom()?);
    }

    Some(atoms)
  }

  fn annotation_atom(&mut self) -> Option<Token<'src>> {
    self.expect_with("identifier or number", |token| {
      matches!(token.kind, TokenKind::Ident | TokenKind::Number)
    })
  }

  fn annotations(&mut self) -> Option<Vec<Annotation<'src>>> {
    let mut annotations = Vec::new();

    while self.accept(TokenKind::At) {
      let name = self.expect(TokenKind::Ident)?;

      let mut arguments = Vec::new();

      if self.accept(TokenKind::LeftParen) {
        arguments.push(self.annotation_argument()?);

        while self.accept(TokenKind::Comma) {
          arguments.push(self.annotation_argument()?);
        }

        self.expect(TokenKind::RightParen)?;
      }

      annotations.push(Annotation { arguments, name });
    }

    Some(annotations)
  }

  fn at_field(&self) -> bool {
    matches!(
      self.tokens.get(self.position..self.position + 2),
      Some([name, colon])
        if name.kind == TokenKind::Ident && colon.kind == TokenKind::Colon
    )
  }

  fn at_item(&self) -> bool {
    self.peek().is_some_and(|token| {
      matches!(token.keyword(), Some("kind" | "token" | "trivia"))
    })
  }

  fn at_label(&self) -> bool {
    self.at_field()
      && self.peek().is_some_and(|token| {
        token.text.starts_with(|c: char| c.is_ascii_uppercase())
      })
  }

  fn atom(&mut self) -> Option<Expression<'src>> {
    let atom =
      self.expect_with("identifier, literal, or `(`", Self::is_atom)?;

    let expression = match atom.kind {
      TokenKind::LeftParen => {
        let expression = self.choice()?;
        self.expect(TokenKind::RightParen)?;
        expression
      }
      TokenKind::Literal { terminated: false } => return None,
      _ => Expression::Atom(atom),
    };

    match self.peek() {
      Some(operator)
        if matches!(
          operator.kind,
          TokenKind::Plus | TokenKind::Question | TokenKind::Star
        ) =>
      {
        self.position += 1;

        Some(Expression::Repetition {
          expression: Box::new(expression),
          operator,
        })
      }
      _ => Some(expression),
    }
  }

  fn choice(&mut self) -> Option<Expression<'src>> {
    self.accept(TokenKind::Pipe);

    let mut alternatives = vec![self.sequence()?];

    while self.accept(TokenKind::Pipe) {
      alternatives.push(self.sequence()?);
    }

    if alternatives.len() == 1 {
      alternatives.pop()
    } else {
      Some(Expression::Choice(alternatives))
    }
  }

  fn element(&mut self) -> Option<Expression<'src>> {
    let name = if self.at_field() {
      let name = self.peek();
      self.position += 2;
      name
    } else {
      None
    };

    let expression = self.atom()?;

    let (alternative_annotations, annotations) = self
      .annotations()?
      .into_iter()
      .partition::<Vec<Annotation>, _>(|annotation| {
        annotation.name.text == "prec"
      });

    self.alternative_annotations.extend(alternative_annotations);

    let expression = if annotations.is_empty() {
      expression
    } else {
      Expression::Annotated {
        annotations,
        expression: Box::new(expression),
      }
    };

    Some(match name {
      Some(name) => Expression::Field {
        expression: Box::new(expression),
        name,
      },
      None => expression,
    })
  }

  fn error(&mut self, expected: impl Display) {
    let (found, range) = match self.peek() {
      Some(token) => (format!("`{}`", token.text), token.range()),
      None => ("end of file".into(), self.end..self.end),
    };

    self.diagnostics.push(Diagnostic::error(
      format!("expected {expected}, found {found}"),
      range,
    ));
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
    self
      .expect_with("`grammar`", |token| token.keyword() == Some("grammar"))?;
    self.expect(TokenKind::Ident)?;
    self.expect(TokenKind::Semicolon)?;
    Some(())
  }

  fn is_atom(token: Token) -> bool {
    matches!(
      token.kind,
      TokenKind::Ident | TokenKind::LeftParen | TokenKind::Literal { .. }
    )
  }

  fn item(&mut self) -> Option<()> {
    match self.peek()?.keyword() {
      Some("kind") => self.kind_declaration(),
      Some("token" | "trivia") => self.token_declaration(),
      Some(_) => self.rule(),
      None => {
        self.error("item");
        None
      }
    }
  }

  fn kind_declaration(&mut self) -> Option<()> {
    self.position += 1;

    let name = self.expect(TokenKind::Ident)?;
    self.expect(TokenKind::Colon)?;

    self.expect_with("`hoisted` or `sequential`", |token| {
      matches!(token.keyword(), Some("hoisted" | "sequential"))
    })?;

    self.expect(TokenKind::Semicolon)?;

    self.grammar.kinds.push(name);

    Some(())
  }

  pub(crate) fn parse(
    source: &'src str,
  ) -> Result<Grammar<'src>, Vec<Diagnostic>> {
    let tokens = Lexer::new(source).collect::<Vec<Token>>();

    let mut parser = Self {
      alternative_annotations: Vec::new(),
      diagnostics: tokens
        .iter()
        .copied()
        .filter_map(Token::diagnostic)
        .collect(),
      end: source.len(),
      grammar: Grammar::default(),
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

    if parser.diagnostics.is_empty() {
      Ok(parser.grammar)
    } else {
      Err(parser.diagnostics)
    }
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

  fn rule(&mut self) -> Option<()> {
    let name = self.peek()?;

    self.position += 1;

    let annotations = self.annotations()?;
    self.expect(TokenKind::Equals)?;
    let alternatives = self.alternatives()?;
    self.expect(TokenKind::Semicolon)?;

    self.grammar.rules.push(Rule {
      alternatives,
      annotations,
      name,
    });

    Some(())
  }

  fn sequence(&mut self) -> Option<Expression<'src>> {
    let mut elements = vec![self.element()?];

    while self.peek().is_some_and(Self::is_atom) {
      elements.push(self.element()?);
    }

    if elements.len() == 1 {
      elements.pop()
    } else {
      Some(Expression::Sequence(elements))
    }
  }

  fn token_declaration(&mut self) -> Option<()> {
    self.position += 1;

    let name = self.expect(TokenKind::Ident)?;
    self.expect(TokenKind::Equals)?;

    let regex = self.expect_with("regex", |token| {
      matches!(token.kind, TokenKind::Regex { .. })
    })?;

    if regex.kind == (TokenKind::Regex { terminated: false }) {
      return None;
    }

    self.validate_regex(regex);

    let annotations = self.annotations()?;

    self.expect(TokenKind::Semicolon)?;

    self
      .grammar
      .tokens
      .push(TokenDeclaration { annotations, name });

    Some(())
  }

  fn validate_regex(&mut self, regex: Token) {
    let pattern = &regex.text[1..regex.text.len() - 1];

    let error = match ast::parse::Parser::new().parse(pattern) {
      Ok(ast) => hir::translate::Translator::new()
        .translate(pattern, &ast)
        .err()
        .map(|error| (error.kind().to_string(), *error.span())),
      Err(error) => Some((error.kind().to_string(), *error.span())),
    };

    if let Some((message, span)) = error {
      let offset = regex.offset + 1;

      self.diagnostics.push(Diagnostic::error(
        format!("invalid regex: {message}"),
        offset + span.start.offset..offset + span.end.offset,
      ));
    }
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
        Parser::parse(source).err().unwrap_or_default(),
        expected
          .iter()
          .map(|(message, range)| Diagnostic::error(*message, range.clone()))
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
        trivia grault = /garply/ @waldo @fred(plugh, 1 | xyzzy);
        Thud = quux 'corge' Thud;
        Garply @waldo = fred;
        Plugh = xyzzy | 'thud' Thud;
        Xyzzy =
          | foo
          | bar;
        Waldo = (foo | 'bar' (baz)?)* qux+ quux?;
        Fred = foo:bar @baz(qux) quux:(corge | 'grault')* @garply;
        Plugh = Foo: bar | Baz: qux:quux @corge;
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
      "grammar foo; token bar = /[baz/;",
      &[("invalid regex: unclosed character class", 26..27)],
    );

    case(
      r"grammar foo; token bar = /\p{Baz}/;",
      &[("invalid regex: Unicode property not found", 26..33)],
    );

    case(
      "grammar foo; token bar = /baz/ @;",
      &[("expected identifier, found `;`", 32..33)],
    );

    case(
      "grammar foo; token bar = /baz/ @qux(;",
      &[("expected identifier or number, found `;`", 36..37)],
    );

    case(
      "grammar foo; token bar = /baz/ @qux(quux;",
      &[("expected `)`, found `;`", 40..41)],
    );

    case(
      "grammar foo; kind bar: baz;",
      &[("expected `hoisted` or `sequential`, found `baz`", 23..26)],
    );

    case(
      "grammar foo; Bar = ;",
      &[("expected identifier, literal, or `(`, found `;`", 19..20)],
    );

    case(
      "grammar foo; Bar = baz | ;",
      &[("expected identifier, literal, or `(`, found `;`", 25..26)],
    );

    case(
      "grammar foo; Bar = baz: ;",
      &[("expected identifier, literal, or `(`, found `;`", 24..25)],
    );

    case(
      "grammar foo; Bar = (baz;",
      &[("expected `)`, found `;`", 23..24)],
    );

    case(
      indoc! {"
        grammar foo;
        Bar = baz
        Qux = quux;
      "},
      &[("expected `;`, found `=`", 27..28)],
    );

    case(
      "grammar foo; Bar = 'baz;",
      &[("unterminated literal", 19..24)],
    );

    case(
      "grammar foo; Bar kind baz: hoisted;",
      &[("expected `=`, found `kind`", 17..21)],
    );

    case(
      "grammar foo; Bar baz; token qux = /quux/;",
      &[("expected `=`, found `baz`", 17..20)],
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
