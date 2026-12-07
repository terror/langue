use super::*;

#[derive(Debug)]
pub struct Language {
  pub(crate) entry: Option<usize>,
  pub(crate) names: Vec<String>,
  pub(crate) patterns: Vec<(SyntaxKind, Pattern)>,
  pub(crate) productions: Vec<Production>,
  pub(crate) trivia: HashSet<SyntaxKind>,
}

impl Language {
  #[must_use]
  pub fn lex(&self, text: &str) -> Vec<Lexeme> {
    let mut lexemes = Vec::new();

    let mut position = 0;

    while let Some(character) = text[position..].chars().next() {
      let rest = &text[position..];

      let (kind, length) = self
        .patterns
        .iter()
        .enumerate()
        .filter_map(|(i, (kind, pattern))| {
          let length = pattern.match_length(rest)?;
          (length > 0).then_some((length, Reverse(i), *kind))
        })
        .max()
        .map_or(
          (SyntaxKind::ERROR_TOKEN, character.len_utf8()),
          |(length, _, kind)| (kind, length),
        );

      lexemes.push(Lexeme {
        kind,
        range: position..position + length,
      });

      position += length;
    }

    lexemes
  }

  #[must_use]
  pub fn name(&self, kind: SyntaxKind) -> &str {
    &self.names[usize::from(kind.0)]
  }

  #[must_use]
  pub fn parse(&self, text: &str) -> Parse {
    Interpreter::parse(self, text)
  }

  #[must_use]
  pub fn tree(&self, parse: &Parse) -> String {
    let mut lines = Vec::new();

    self.write_node(&mut lines, &parse.green, 0, 0);

    lines.extend(parse.errors.iter().map(|error| {
      format!(
        "error@{}..{}: {}",
        error.range.start, error.range.end, error.message
      )
    }));

    let mut tree = lines.join("\n");
    tree.push('\n');
    tree
  }

  #[must_use]
  pub fn trivia(&self, kind: SyntaxKind) -> bool {
    self.trivia.contains(&kind)
  }

  fn write_node(
    &self,
    lines: &mut Vec<String>,
    node: &GreenNodeData,
    offset: usize,
    depth: usize,
  ) {
    lines.push(format!(
      "{:indent$}{}@{}..{}",
      "",
      self.name(SyntaxKind(node.kind().0)),
      offset,
      offset + usize::from(node.text_len()),
      indent = depth * 2,
    ));

    let mut offset = offset;

    for child in node.children() {
      match child {
        NodeOrToken::Node(node) => {
          self.write_node(lines, node, offset, depth + 1);
        }
        NodeOrToken::Token(token) => lines.push(format!(
          "{:indent$}{}@{}..{} {:?}",
          "",
          self.name(SyntaxKind(token.kind().0)),
          offset,
          offset + usize::from(token.text_len()),
          token.text(),
          indent = (depth + 1) * 2,
        )),
      }

      offset += usize::from(child.text_len());
    }
  }
}

impl FromStr for Language {
  type Err = Vec<Diagnostic>;

  fn from_str(source: &str) -> Result<Self, Self::Err> {
    let grammar = Parser::parse(source)?;

    let diagnostics = Analyzer::analyze(&grammar);

    if diagnostics
      .iter()
      .any(|diagnostic| diagnostic.severity == Severity::Error)
    {
      return Err(diagnostics);
    }

    Compiler::compile(&grammar)
  }
}

#[cfg(test)]
mod tests {
  use {super::*, indoc::indoc, pretty_assertions::assert_eq};

  #[test]
  fn invalid() {
    assert_eq!(
      "grammar foo; Bar = baz;".parse::<Language>().unwrap_err(),
      vec![Diagnostic::new("undefined rule or token `baz`", 19..22)],
    );
  }

  #[test]
  fn lex() {
    #[track_caller]
    fn case(text: &str, expected: &[&str]) {
      let language = r"
        grammar foo;
        token bar = /[a-z]+/;
        token baz = /[a-z]+/;
        token qux = /z*/;
        trivia quux = /\s+/;
        Corge = 'fn' '\'' bar baz qux;
      "
      .parse::<Language>()
      .unwrap();

      assert_eq!(
        language
          .lex(text)
          .iter()
          .map(|lexeme| {
            format!(
              "{}{}@{}..{}",
              language.name(lexeme.kind),
              if language.trivia(lexeme.kind) {
                "~"
              } else {
                ""
              },
              lexeme.range.start,
              lexeme.range.end,
            )
          })
          .collect::<Vec<String>>(),
        expected,
      );
    }

    case("", &[]);
    case("fn", &["'fn'@0..2"]);
    case("fnx", &["bar@0..3"]);
    case("a b", &["bar@0..1", "quux~@1..2", "bar@2..3"]);
    case("'", &[r"'\''@0..1"]);
    case("é", &["ERROR_TOKEN@0..2"]);
  }

  #[test]
  fn parse() {
    #[track_caller]
    fn case(text: &str, expected: &str) {
      let language = r"
        grammar foo;
        token bar = /[a-z]+/;
        trivia space = /\s+/;
        Baz = Qux* ';';
        Qux = Corge: '(' bar ')' | Grault: bar;
      "
      .parse::<Language>()
      .unwrap();

      assert_eq!(language.tree(&language.parse(text)), expected);
    }

    case(
      "(a) b;",
      indoc! {r#"
        ROOT@0..6
          Baz@0..6
            Corge@0..3
              '('@0..1 "("
              bar@1..2 "a"
              ')'@2..3 ")"
            space@3..4 " "
            Grault@4..5
              bar@4..5 "b"
            ';'@5..6 ";"
      "#},
    );

    case(
      "(a b;",
      indoc! {r#"
        ROOT@0..5
          Baz@0..5
            Corge@0..2
              '('@0..1 "("
              bar@1..2 "a"
            space@2..3 " "
            Grault@3..4
              bar@3..4 "b"
            ';'@4..5 ";"
        error@3..4: expected `')'`, found `b`
      "#},
    );

    case(
      "a ) b;",
      indoc! {r#"
        ROOT@0..6
          Baz@0..6
            Grault@0..1
              bar@0..1 "a"
            space@1..2 " "
            ERROR@2..3
              ')'@2..3 ")"
            space@3..4 " "
            Grault@4..5
              bar@4..5 "b"
            ';'@5..6 ";"
        error@2..3: expected one of `';'`, `'('`, `bar`, found `)`
      "#},
    );

    case(
      "a; b",
      indoc! {r#"
        ROOT@0..4
          Baz@0..2
            Grault@0..1
              bar@0..1 "a"
            ';'@1..2 ";"
          space@2..3 " "
          ERROR@3..4
            bar@3..4 "b"
        error@3..4: expected end of file, found `b`
      "#},
    );
  }

  #[test]
  fn precedence() {
    #[track_caller]
    fn case(text: &str, expected: &str) {
      let language = "
        grammar foo;
        token bar = /[a-z]+/;
        Baz =
          | Qux: Baz '+' Baz @prec(1, left)
          | Quux: Baz '*' Baz @prec(2, left)
          | Corge: Baz '^' Baz @prec(3, right)
          | Garply: '-' Baz @prec(4, prefix)
          | Waldo: Baz '!' @prec(5, postfix)
          | Grault: bar;
      "
      .parse::<Language>()
      .unwrap();

      assert_eq!(language.tree(&language.parse(text)), expected);
    }

    case(
      "a+b*c",
      indoc! {r#"
        ROOT@0..5
          Qux@0..5
            Grault@0..1
              bar@0..1 "a"
            '+'@1..2 "+"
            Quux@2..5
              Grault@2..3
                bar@2..3 "b"
              '*'@3..4 "*"
              Grault@4..5
                bar@4..5 "c"
      "#},
    );

    case(
      "a+b+c",
      indoc! {r#"
        ROOT@0..5
          Qux@0..5
            Qux@0..3
              Grault@0..1
                bar@0..1 "a"
              '+'@1..2 "+"
              Grault@2..3
                bar@2..3 "b"
            '+'@3..4 "+"
            Grault@4..5
              bar@4..5 "c"
      "#},
    );

    case(
      "a^b^c",
      indoc! {r#"
        ROOT@0..5
          Corge@0..5
            Grault@0..1
              bar@0..1 "a"
            '^'@1..2 "^"
            Corge@2..5
              Grault@2..3
                bar@2..3 "b"
              '^'@3..4 "^"
              Grault@4..5
                bar@4..5 "c"
      "#},
    );

    case(
      "-a*b",
      indoc! {r#"
        ROOT@0..4
          Quux@0..4
            Garply@0..2
              '-'@0..1 "-"
              Grault@1..2
                bar@1..2 "a"
            '*'@2..3 "*"
            Grault@3..4
              bar@3..4 "b"
      "#},
    );

    case(
      "-a!",
      indoc! {r#"
        ROOT@0..3
          Garply@0..3
            '-'@0..1 "-"
            Waldo@1..3
              Grault@1..2
                bar@1..2 "a"
              '!'@2..3 "!"
      "#},
    );
  }
}
