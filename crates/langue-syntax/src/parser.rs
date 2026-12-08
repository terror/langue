use super::*;

const MAX_DEPTH: usize = 64;

pub struct Parser<'src> {
  alternative_annotations: Vec<Annotation<'src>>,
  depth: usize,
  diagnostics: Vec<Diagnostic>,
  end: usize,
  header: Range<usize>,
  import: bool,
  imports: Vec<ImportDeclaration<'src>>,
  indent: Option<Token<'src>>,
  kinds: Vec<KindDeclaration<'src>>,
  languages: Vec<LanguageDeclaration<'src>>,
  layouts: Vec<LayoutDeclaration<'src>>,
  modes: Vec<ModeDeclaration<'src>>,
  name: Option<Token<'src>>,
  position: usize,
  rules: Vec<Rule<'src>>,
  token_declarations: Vec<TokenDeclaration<'src>>,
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

  fn accept_adjacent(&mut self, previous: Token, kind: TokenKind) -> bool {
    let accepted = self.peek().is_some_and(|token| {
      token.kind == kind && token.offset == previous.range().end
    });

    if accepted {
      self.position += 1;
    }

    accepted
  }

  fn accept_field(&mut self, at: fn(&Self) -> bool) -> Option<Token<'src>> {
    if !at(self) {
      return None;
    }

    let name = self.peek();

    self.position += 2;

    name
  }

  fn alternative(&mut self) -> Option<Alternative<'src>> {
    self.alternative_annotations.clear();

    let label = self.accept_field(Self::at_label);

    let expression = self.sequence()?;

    Some(Alternative {
      annotations: mem::take(&mut self.alternative_annotations),
      expression,
      label,
    })
  }

  fn alternatives(&mut self) -> Option<Vec<Alternative<'src>>> {
    self.accept(TokenKind::Pipe);
    self.separated(TokenKind::Pipe, Self::alternative)
  }

  fn annotation_argument(&mut self) -> Option<Argument<'src>> {
    let key = self.annotation_key();

    let values = self.separated(TokenKind::Pipe, Self::annotation_atom)?;

    Some(Argument { key, values })
  }

  fn annotation_atom(&mut self) -> Option<Token<'src>> {
    self.expect_with("identifier or number", |token| {
      matches!(token.kind, TokenKind::Ident | TokenKind::Number)
    })
  }

  fn annotation_key(&mut self) -> Option<Token<'src>> {
    let [key, colon] = self.tokens.get(self.position..self.position + 2)?
    else {
      return None;
    };

    if key.kind != TokenKind::Ident || colon.kind != TokenKind::Colon {
      return None;
    }

    self.position += 2;

    Some(*key)
  }

  fn annotations(&mut self) -> Option<Vec<Annotation<'src>>> {
    let mut annotations = Vec::new();

    while let Some(at) = self.peek().filter(|token| token.kind == TokenKind::At)
    {
      self.position += 1;

      let name =
        self.expect_with("identifier immediately after `@`", |token| {
          token.kind == TokenKind::Ident && token.offset == at.range().end
        })?;

      let arguments = if self.accept_adjacent(name, TokenKind::LeftParen) {
        let arguments =
          self.separated(TokenKind::Comma, Self::annotation_argument)?;
        self.expect(TokenKind::RightParen)?;
        arguments
      } else {
        Vec::new()
      };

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
    self.keyword().is_some()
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
        if self.depth == MAX_DEPTH {
          self.diagnostics.push(Diagnostic::new(
            "maximum nesting depth exceeded",
            atom.range(),
          ));
          return None;
        }

        self.depth += 1;
        let expression = self.choice();
        self.depth -= 1;

        let expression = expression?;
        self.expect(TokenKind::RightParen)?;
        expression
      }
      TokenKind::Literal { terminated: false } => return None,
      TokenKind::Literal { terminated: true } => Expression::Literal(atom),
      _ if atom.text == EOF => Expression::Eof(atom),
      _ => Expression::Name(atom),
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

    let mut alternatives = self.separated(TokenKind::Pipe, Self::sequence)?;

    if alternatives.len() == 1 {
      alternatives.pop()
    } else {
      Some(Expression::Choice(alternatives))
    }
  }

  fn element(&mut self) -> Option<Expression<'src>> {
    let mut names = Vec::new();

    while let Some(name) = self.accept_field(Self::at_field) {
      names.push(name);
    }

    let expression = self.atom()?;

    let (alternative_annotations, annotations) = self
      .annotations()?
      .into_iter()
      .partition::<Vec<Annotation>, _>(|annotation| {
        annotation.kind() == Some(AnnotationKind::Prec)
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

    let mut expression = expression;

    for name in names.into_iter().rev() {
      expression = Expression::Field {
        expression: Box::new(expression),
        name,
      };
    }

    Some(expression)
  }

  fn error(&mut self, expected: impl Display) {
    let (found, range) = match self.peek() {
      Some(token) => (format!("`{}`", token.text), token.range()),
      None => ("end of file".into(), self.end..self.end),
    };

    self.diagnostics.push(Diagnostic::new(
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
    let headerless = self.import && !self.headed();

    if !headerless && self.header().is_none() {
      self.recover();
    }

    while self.peek().is_some() {
      if self.item().is_none() {
        self.recover();
      }
    }
  }

  fn headed(&self) -> bool {
    matches!(
      self.tokens.get(self.position..self.position + 2),
      Some([keyword, name])
        if keyword.ident() == Some("grammar") && name.kind == TokenKind::Ident
    )
  }

  fn header(&mut self) -> Option<()> {
    let keyword = self
      .expect_with("`grammar`", |token| token.ident() == Some("grammar"))?;
    self.name = Some(self.expect(TokenKind::Ident)?);
    let semicolon = self.expect(TokenKind::Semicolon)?;
    self.header = keyword.offset..semicolon.range().end;
    Some(())
  }

  fn import_declaration(&mut self) -> Option<()> {
    let keyword = self.tokens[self.position];

    self.position += 1;

    let path = self.expect_with("literal", |token| {
      matches!(token.kind, TokenKind::Literal { .. })
    })?;

    let semicolon = self.expect(TokenKind::Semicolon)?;

    self.imports.push(ImportDeclaration {
      path,
      range: keyword.offset..semicolon.range().end,
    });

    Some(())
  }

  fn indent_declaration(&mut self) -> Option<()> {
    self.position += 1;

    let width = self.expect(TokenKind::Number)?;
    self.expect(TokenKind::Semicolon)?;

    if self.indent.is_some() {
      self.diagnostics.push(Diagnostic::new(
        "duplicate `indent` declaration",
        width.range(),
      ));
    } else if !width.text.parse::<usize>().is_ok_and(|width| width > 0) {
      self.diagnostics.push(Diagnostic::new(
        format!("invalid indent width `{}`", width.text),
        width.range(),
      ));
    }

    self.indent = Some(width);

    Some(())
  }

  fn is_atom(token: Token) -> bool {
    matches!(
      token.kind,
      TokenKind::Ident | TokenKind::LeftParen | TokenKind::Literal { .. }
    )
  }

  fn item(&mut self) -> Option<()> {
    if self.peek()?.ident().is_none() {
      self.error("item");
      return None;
    }

    match self.keyword() {
      Some(Keyword::Import) => self.import_declaration(),
      Some(Keyword::Indent) => self.indent_declaration(),
      Some(Keyword::Kind) => self.kind_declaration(),
      Some(Keyword::Language) => self.language_declaration(),
      Some(Keyword::Layout) => self.layout_declaration(),
      Some(Keyword::Mode) => self.mode_declaration(),
      Some(Keyword::Token | Keyword::Trivia) => self.token_declaration(),
      None => self.rule(),
    }
  }

  fn keyword(&self) -> Option<Keyword> {
    let [keyword, next] = self.tokens.get(self.position..self.position + 2)?
    else {
      return None;
    };

    let keyword = keyword.ident()?.parse::<Keyword>().ok()?;

    let expected = match keyword {
      Keyword::Import => matches!(next.kind, TokenKind::Literal { .. }),
      Keyword::Indent
      | Keyword::Kind
      | Keyword::Language
      | Keyword::Layout
      | Keyword::Mode
      | Keyword::Token
      | Keyword::Trivia => {
        matches!(next.kind, TokenKind::Ident | TokenKind::Number)
      }
    };

    expected.then_some(keyword)
  }

  fn kind_declaration(&mut self) -> Option<()> {
    self.position += 1;

    let name = self.expect(TokenKind::Ident)?;
    self.expect(TokenKind::Colon)?;

    let visibility = self
      .expect_with("`hoisted` or `sequential`", |token| {
        token
          .ident()
          .is_some_and(|keyword| keyword.parse::<Visibility>().is_ok())
      })?
      .text
      .parse::<Visibility>()
      .ok()?;

    let annotations = self.annotations()?;

    self.expect(TokenKind::Semicolon)?;

    self.kinds.push(KindDeclaration {
      annotations,
      name,
      visibility,
    });

    Some(())
  }

  fn language_declaration(&mut self) -> Option<()> {
    self.position += 1;

    let name = self.expect(TokenKind::Ident)?;

    self.expect(TokenKind::Equals)?;

    let path = self.expect_with("literal", |token| {
      matches!(token.kind, TokenKind::Literal { .. })
    })?;

    self.expect(TokenKind::Semicolon)?;

    self.languages.push(LanguageDeclaration { name, path });

    Some(())
  }

  fn layout_declaration(&mut self) -> Option<()> {
    self.position += 1;

    let name = self.expect(TokenKind::Ident)?;
    self.expect(TokenKind::Colon)?;

    let layout = self
      .expect_with("`indent`, `dedent` or `newline`", |token| {
        token
          .ident()
          .is_some_and(|layout| layout.parse::<Layout>().is_ok())
      })?
      .text
      .parse::<Layout>()
      .ok()?;

    self.expect(TokenKind::Semicolon)?;

    self.layouts.push(LayoutDeclaration { layout, name });

    Some(())
  }

  fn mode_declaration(&mut self) -> Option<()> {
    self.position += 1;

    let name = self.expect(TokenKind::Ident)?;

    let annotations = self.annotations()?;

    self.expect(TokenKind::Semicolon)?;

    self.modes.push(ModeDeclaration { annotations, name });

    Some(())
  }

  pub fn parse(source: &'src str) -> Result<Grammar<'src>, Vec<Diagnostic>> {
    Self::run(source, false)
  }

  pub(crate) fn parse_import(
    source: &'src str,
  ) -> Result<Grammar<'src>, Vec<Diagnostic>> {
    Self::run(source, true)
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

    self.rules.push(Rule {
      alternatives,
      annotations,
      name,
    });

    Some(())
  }

  fn run(
    source: &'src str,
    import: bool,
  ) -> Result<Grammar<'src>, Vec<Diagnostic>> {
    let tokens = Lexer::new(source).collect::<Vec<Token>>();

    let mut parser = Self {
      alternative_annotations: Vec::new(),
      depth: 0,
      diagnostics: tokens
        .iter()
        .copied()
        .filter_map(Token::diagnostic)
        .collect(),
      end: source.len(),
      header: 0..0,
      import,
      imports: Vec::new(),
      indent: None,
      kinds: Vec::new(),
      languages: Vec::new(),
      layouts: Vec::new(),
      modes: Vec::new(),
      name: None,
      position: 0,
      rules: Vec::new(),
      token_declarations: Vec::new(),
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

    let anonymous = parser.import.then_some(Token {
      kind: TokenKind::Ident,
      offset: 0,
      text: "",
    });

    match parser.name.or(anonymous) {
      Some(name) if parser.diagnostics.is_empty() => Ok(Grammar {
        header: parser.header,
        imports: parser.imports,
        indent: parser.indent,
        kinds: parser.kinds,
        languages: parser.languages,
        layouts: parser.layouts,
        modes: parser.modes,
        name,
        rules: parser.rules,
        tokens: parser.token_declarations,
      }),
      _ => Err(
        parser
          .diagnostics
          .into_iter()
          .map(|diagnostic| diagnostic.code("syntax"))
          .collect(),
      ),
    }
  }

  fn separated<T>(
    &mut self,
    separator: TokenKind,
    f: impl Fn(&mut Self) -> Option<T>,
  ) -> Option<Vec<T>> {
    let mut items = vec![f(self)?];

    while self.accept(separator) {
      items.push(f(self)?);
    }

    Some(items)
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
    let trivia = self.keyword() == Some(Keyword::Trivia);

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

    self.token_declarations.push(TokenDeclaration {
      annotations,
      name,
      regex,
      trivia,
    });

    Some(())
  }

  fn validate_regex(&mut self, regex: Token) {
    let pattern = regex.contents();

    let error = match ast::parse::Parser::new().parse(pattern) {
      Ok(ast) => hir::translate::Translator::new()
        .translate(pattern, &ast)
        .err()
        .map(|error| (error.kind().to_string(), *error.span())),
      Err(error) => Some((error.kind().to_string(), *error.span())),
    };

    if let Some((message, span)) = error {
      let offset = regex.offset + 1;

      self.diagnostics.push(Diagnostic::new(
        format!("invalid regex: {message}"),
        offset + span.start.offset..offset + span.end.offset,
      ));
    }
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    hegel::{TestCase, generators},
    indoc::indoc,
    pretty_assertions::assert_eq,
    std::{sync::LazyLock, thread},
  };

  const GRAMMARS: [&str; 6] = [
    include_str!("../../../examples/graphql.langue"),
    include_str!("../../../examples/json.langue"),
    include_str!("../../../examples/just.langue"),
    include_str!("../../../examples/langue.langue"),
    include_str!("../../../examples/lua.langue"),
    include_str!("../../../examples/python.langue"),
  ];

  static LANGUE: LazyLock<Language> = LazyLock::new(|| {
    include_str!("../../../examples/langue.langue")
      .parse::<Language>()
      .unwrap()
  });

  macro_rules! test {
    {
      name: $name:ident,
      text: $text:expr,
      tree: $tree:expr $(,)?
    } => {
      #[test]
      fn $name() {
        test($text, $tree);
      }
    };
  }

  macro_rules! error {
    {
      name: $name:ident,
      text: $text:expr,
      diagnostics: [$(($message:expr, $range:expr)),* $(,)?] $(,)?
    } => {
      #[test]
      fn $name() {
        error($text, &[$(Diagnostic::new($message, $range).code("syntax")),*]);
      }
    };
  }

  fn declarations(grammar: &Grammar) -> Vec<(usize, String)> {
    let kinds = grammar
      .kinds
      .iter()
      .map(|kind| (kind.name.offset, format!("kind {}", kind.name.text)));

    let layouts = grammar.layouts.iter().map(|layout| {
      (layout.name.offset, format!("layout {}", layout.name.text))
    });

    let modes = grammar
      .modes
      .iter()
      .map(|mode| (mode.name.offset, format!("mode {}", mode.name.text)));

    let tokens = grammar
      .tokens
      .iter()
      .map(|token| (token.name.offset, format!("token {}", token.name.text)));

    let rules = grammar.rules.iter().map(|rule| {
      (
        rule.name.offset,
        format!("rule {} {}", rule.name.text, rule.alternatives.len()),
      )
    });

    let mut declarations = kinds
      .chain(layouts)
      .chain(modes)
      .chain(tokens)
      .chain(rules)
      .collect::<Vec<(usize, String)>>();

    declarations.sort();

    declarations
  }

  fn draw(tc: &TestCase, max: usize) -> usize {
    tc.draw(generators::integers::<usize>().max_value(max))
  }

  #[track_caller]
  fn error(text: &str, expected: &[Diagnostic]) {
    assert_eq!(Parser::parse(text).unwrap_err(), expected);
  }

  fn pieces(text: &'static str) -> Vec<&'static str> {
    Lexer::new(text).map(|token| token.text).collect()
  }

  fn self_hosted_declarations(parse: &Parse) -> Vec<(usize, String)> {
    parse
      .syntax()
      .descendants()
      .filter_map(|node| {
        let name = node
          .children_with_tokens()
          .filter_map(NodeOrToken::into_token)
          .find(|token| LANGUE.name(token.kind()) == "name")?;

        let declaration = match LANGUE.name(node.kind()) {
          "Kind" => format!("kind {}", name.text()),
          "Layout" => format!("layout {}", name.text()),
          "Mode" => format!("mode {}", name.text()),
          "Rule" => format!(
            "rule {} {}",
            name.text(),
            node
              .children()
              .filter(|child| LANGUE.name(child.kind()) == "Alternative")
              .count()
          ),
          "Token" => format!("token {}", name.text()),
          _ => return None,
        };

        Some((usize::from(name.text_range().start()), declaration))
      })
      .collect()
  }

  #[track_caller]
  fn test(text: &str, expected: &str) {
    assert_eq!(Parser::parse(text).unwrap().tree(), expected);
  }

  #[test]
  fn depth() {
    let grammar = |depth| {
      format!(
        "grammar foo; Bar = {}'quux'{};",
        "('foo' bar:".repeat(depth),
        "* @greedy 'baz' | 'qux')".repeat(depth),
      )
    };

    let deepest = grammar(MAX_DEPTH);

    thread::Builder::new()
      .stack_size(1 << 20)
      .spawn(move || {
        assert_eq!(check(&deepest), Vec::new());
      })
      .unwrap()
      .join()
      .unwrap();

    error(
      &grammar(MAX_DEPTH + 1),
      &[Diagnostic::new("maximum nesting depth exceeded", 723..724)
        .code("syntax")],
    );
  }

  #[hegel::test]
  fn self_hosted_grammar_agrees(tc: TestCase) {
    let pool = GRAMMARS.into_iter().flat_map(pieces).collect::<Vec<&str>>();

    let mut pieces = pieces(GRAMMARS[draw(&tc, GRAMMARS.len() - 1)]);

    for _ in 0..=draw(&tc, 3) {
      let index = draw(&tc, pieces.len());

      let piece = pool[draw(&tc, pool.len() - 1)];

      match draw(&tc, 2) {
        0 => pieces.insert(index, piece),
        1 if index < pieces.len() => {
          pieces.remove(index);
        }
        _ if index < pieces.len() => pieces[index] = piece,
        _ => {}
      }
    }

    let text = pieces.concat();

    let grammar = Parser::parse_import(&text);

    let parse = LANGUE.parse(&text);

    assert_eq!(
      grammar.is_ok(),
      parse.errors.is_empty(),
      "{text}\n{:?}\n{:?}",
      grammar.as_ref().err(),
      parse.errors,
    );

    if let Ok(grammar) = grammar {
      assert_eq!(
        self_hosted_declarations(&parse),
        declarations(&grammar),
        "{text}"
      );
    }
  }

  test! {
    name: header,
    text: "grammar foo;",
    tree: "(grammar)",
  }

  test! {
    name: comment,
    text: "// foo\ngrammar bar;",
    tree: "(grammar)",
  }

  test! {
    name: kind,
    text: "grammar foo; kind bar: hoisted; kind baz: sequential;",
    tree: "(grammar (kind bar hoisted) (kind baz sequential))",
  }

  test! {
    name: layout,
    text: "grammar foo; layout bar: indent; layout baz: newline;",
    tree: "(grammar (layout bar indent) (layout baz newline))",
  }

  test! {
    name: import,
    text: "grammar foo; import 'bar.langue'; import = baz;",
    tree: "(grammar (import 'bar.langue') (rule import baz))",
  }

  test! {
    name: language,
    text: "grammar foo; language bar = 'baz.langue'; language = qux;",
    tree: "(grammar (language bar 'baz.langue') (rule language qux))",
  }

  test! {
    name: mode,
    text: "grammar foo; mode bar; mode baz @inject(qux);",
    tree: "(grammar (mode bar) (mode baz @inject(qux)))",
  }

  test! {
    name: indent,
    text: "grammar foo; indent 4;",
    tree: "(grammar (indent 4))",
  }

  error! {
    name: indent_duplicate,
    text: "grammar foo; indent 2; indent 4;",
    diagnostics: [("duplicate `indent` declaration", 30..31)],
  }

  error! {
    name: indent_invalid,
    text: "grammar foo; indent 99999999999999999999;",
    diagnostics: [("invalid indent width `99999999999999999999`", 20..40)],
  }

  error! {
    name: indent_zero,
    text: "grammar foo; indent 0;",
    diagnostics: [("invalid indent width `0`", 20..21)],
  }

  test! {
    name: keyword_rule_names,
    text: "grammar foo; kind = mode; trivia @bar = baz;",
    tree: "(grammar (rule kind mode) (rule trivia @bar baz))",
  }

  test! {
    name: kind_annotations,
    text: "grammar foo; kind bar: hoisted @builtin(baz | qux);",
    tree: "(grammar (kind bar hoisted @builtin(baz | qux)))",
  }

  test! {
    name: token,
    text: "grammar foo; token bar = /baz/; trivia qux = /quux/;",
    tree: "(grammar (token bar) (trivia qux))",
  }

  test! {
    name: token_annotations,
    text: "grammar foo; token bar = /baz/ @qux @quux(corge, 1 | grault);",
    tree: "(grammar (token bar @qux @quux(corge, 1 | grault)))",
  }

  test! {
    name: sequence,
    text: "grammar foo; Bar = baz 'qux' Quux;",
    tree: "(grammar (rule Bar (baz 'qux' Quux)))",
  }

  test! {
    name: annotation_before_group,
    text: "grammar foo; Bar = baz @qux (quux);",
    tree: "(grammar (rule Bar ((@qux baz) quux)))",
  }

  test! {
    name: rule_annotations,
    text: "grammar foo; Bar @baz @qux(quux) = corge;",
    tree: "(grammar (rule Bar @baz @qux(quux) corge))",
  }

  test! {
    name: alternatives,
    text: "grammar foo; Bar = baz | 'qux' Quux;",
    tree: "(grammar (rule Bar (| baz ('qux' Quux))))",
  }

  test! {
    name: leading_pipe,
    text: indoc! {"
      grammar foo;
      Bar =
        | baz
        | qux;
    "},
    tree: "(grammar (rule Bar (| baz qux)))",
  }

  test! {
    name: repetitions,
    text: "grammar foo; Bar = (baz | 'qux' (quux)?)* corge+ grault?;",
    tree: "(grammar (rule Bar ((* (| baz ('qux' (? quux)))) (+ corge) (? grault))))",
  }

  test! {
    name: fields,
    text: "grammar foo; Bar = baz:qux @quux(corge) grault:(garply | 'waldo')* @fred;",
    tree: "(grammar (rule Bar (baz:(@quux(corge) qux) grault:(@fred (* (| garply 'waldo'))))))",
  }

  test! {
    name: field_chain,
    text: "grammar foo; Bar = baz:qux:quux;",
    tree: "(grammar (rule Bar baz:qux:quux))",
  }

  test! {
    name: labels,
    text: "grammar foo; Bar = Baz: qux | Quux: corge:grault;",
    tree: "(grammar (rule Bar (| Baz:qux Quux:corge:grault)))",
  }

  test! {
    name: nested_label_is_field,
    text: "grammar foo; Bar = (Baz: qux);",
    tree: "(grammar (rule Bar Baz:qux))",
  }

  test! {
    name: keyed_annotation_argument,
    text: "grammar foo; Bar = baz @ref(qux, in: quux);",
    tree: "(grammar (rule Bar (@ref(qux, in: quux) baz)))",
  }

  test! {
    name: precedence,
    text: "grammar foo; Bar = Baz: Bar '+' Bar @prec(1, left) @qux;",
    tree: "(grammar (rule Bar Baz:(@prec(1, left) (Bar '+' (@qux Bar)))))",
  }

  #[test]
  fn parse_import() {
    #[track_caller]
    fn case(text: &str, expected: &str) {
      assert_eq!(Parser::parse_import(text).unwrap().tree(), expected);
    }

    case("token foo = /bar/;", "(grammar (token foo))");
    case("grammar foo; Bar = 'baz';", "(grammar (rule Bar 'baz'))");
    case("grammar = foo;", "(grammar (rule grammar foo))");
  }

  error! {
    name: missing_header,
    text: "",
    diagnostics: [("expected `grammar`, found end of file", 0..0)],
  }

  error! {
    name: header_not_first,
    text: "token foo = /bar/;",
    diagnostics: [("expected `grammar`, found `token`", 0..5)],
  }

  error! {
    name: header_missing_name,
    text: "grammar ;",
    diagnostics: [("expected identifier, found `;`", 8..9)],
  }

  error! {
    name: token_missing_semicolon,
    text: indoc! {"
      grammar foo;
      token bar = /baz/
      token qux = /quux/;
    "},
    diagnostics: [("expected `;`, found `token`", 31..36)],
  }

  error! {
    name: token_missing_equals,
    text: "grammar foo; token bar /baz/;",
    diagnostics: [("expected `=`, found `/baz/`", 23..28)],
  }

  error! {
    name: token_missing_regex,
    text: "grammar foo; token bar = baz;",
    diagnostics: [("expected regex, found `baz`", 25..28)],
  }

  error! {
    name: invalid_regex,
    text: "grammar foo; token bar = /[baz/;",
    diagnostics: [("invalid regex: unclosed character class", 26..27)],
  }

  error! {
    name: invalid_regex_translation,
    text: r"grammar foo; token bar = /\p{Baz}/;",
    diagnostics: [("invalid regex: Unicode property not found", 26..33)],
  }

  error! {
    name: annotation_missing_name,
    text: "grammar foo; token bar = /baz/ @;",
    diagnostics: [("expected identifier immediately after `@`, found `;`", 32..33)],
  }

  error! {
    name: annotation_name_after_whitespace,
    text: "grammar foo; token bar = /baz/ @ qux;",
    diagnostics: [("expected identifier immediately after `@`, found `qux`", 33..36)],
  }

  error! {
    name: annotation_missing_argument,
    text: "grammar foo; token bar = /baz/ @qux(;",
    diagnostics: [("expected identifier or number, found `;`", 36..37)],
  }

  error! {
    name: annotation_unclosed,
    text: "grammar foo; token bar = /baz/ @qux(quux;",
    diagnostics: [("expected `)`, found `;`", 40..41)],
  }

  error! {
    name: kind_invalid_visibility,
    text: "grammar foo; kind bar: baz;",
    diagnostics: [("expected `hoisted` or `sequential`, found `baz`", 23..26)],
  }

  error! {
    name: layout_invalid,
    text: "grammar foo; layout bar: baz;",
    diagnostics: [("expected `indent`, `dedent` or `newline`, found `baz`", 25..28)],
  }

  error! {
    name: rule_empty,
    text: "grammar foo; Bar = ;",
    diagnostics: [("expected identifier, literal, or `(`, found `;`", 19..20)],
  }

  error! {
    name: alternative_empty,
    text: "grammar foo; Bar = baz | ;",
    diagnostics: [("expected identifier, literal, or `(`, found `;`", 25..26)],
  }

  error! {
    name: field_missing_atom,
    text: "grammar foo; Bar = baz: ;",
    diagnostics: [("expected identifier, literal, or `(`, found `;`", 24..25)],
  }

  error! {
    name: group_unclosed,
    text: "grammar foo; Bar = (baz;",
    diagnostics: [("expected `)`, found `;`", 23..24)],
  }

  error! {
    name: rule_missing_semicolon,
    text: indoc! {"
      grammar foo;
      Bar = baz
      Qux = quux;
    "},
    diagnostics: [("expected `;`, found `=`", 27..28)],
  }

  error! {
    name: unterminated_literal,
    text: "grammar foo; Bar = 'baz;",
    diagnostics: [("unterminated literal", 19..24)],
  }

  error! {
    name: recover_at_kind,
    text: "grammar foo; Bar kind baz: hoisted;",
    diagnostics: [("expected `=`, found `kind`", 17..21)],
  }

  error! {
    name: recover_at_semicolon,
    text: "grammar foo; Bar baz; token qux = /quux/;",
    diagnostics: [("expected `=`, found `baz`", 17..20)],
  }

  error! {
    name: unterminated_regex,
    text: indoc! {"
      grammar foo;
      token bar = /baz;
      token qux = /quux/;
    "},
    diagnostics: [("unterminated regex", 25..30)],
  }

  error! {
    name: unexpected_character,
    text: "grammar foo; $",
    diagnostics: [("unexpected character `$`", 13..14)],
  }

  error! {
    name: unterminated_literal_item,
    text: "grammar foo; 'bar",
    diagnostics: [
      ("unterminated literal", 13..17),
      ("expected item, found `'bar`", 13..17),
    ],
  }
}
