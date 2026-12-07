use super::*;

#[derive(Debug)]
pub struct Language {
  names: Vec<String>,
  patterns: Vec<(SyntaxKind, Pattern)>,
  trivia: HashSet<SyntaxKind>,
}

impl Language {
  fn kind(&mut self, name: &str) -> SyntaxKind {
    let kind = SyntaxKind(u16::try_from(self.names.len()).unwrap_or(u16::MAX));
    self.names.push(name.into());
    kind
  }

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
  pub fn trivia(&self, kind: SyntaxKind) -> bool {
    self.trivia.contains(&kind)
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

    let mut language = Self {
      names: vec!["ROOT".into(), "ERROR".into(), "ERROR_TOKEN".into()],
      patterns: Vec::new(),
      trivia: HashSet::new(),
    };

    let mut literals = Vec::new();

    let mut seen = HashSet::new();

    for rule in &grammar.rules {
      for alternative in &rule.alternatives {
        alternative.expression.walk(&mut |expression| {
          if let Expression::Atom(token) = expression
            && matches!(token.kind, TokenKind::Literal { .. })
            && seen.insert(token.text)
          {
            literals.push(*token);
          }
        });
      }
    }

    for literal in literals {
      let kind = language.kind(literal.text);
      language
        .patterns
        .push((kind, Pattern::Literal(literal.unescape())));
    }

    for token in &grammar.tokens {
      let pattern = &token.regex.text[1..token.regex.text.len() - 1];

      let regex =
        Regex::new(&format!(r"\A(?:{pattern})")).map_err(|error| {
          vec![Diagnostic::new(
            format!("invalid regex: {error}"),
            token.regex.range(),
          )]
        })?;

      let kind = language.kind(token.name.text);

      if token.trivia {
        language.trivia.insert(kind);
      }

      language.patterns.push((kind, Pattern::Regex(regex)));
    }

    Ok(language)
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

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
}
