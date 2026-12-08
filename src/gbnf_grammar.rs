use super::*;

pub(crate) struct GbnfGrammar<'a, 'src> {
  pub(crate) context: &'a Context<'a, 'src>,
  pub(crate) patterns: Vec<String>,
  pub(crate) trivia: Vec<String>,
}

impl<'src> GbnfGrammar<'_, 'src> {
  fn alternatives(expressions: Vec<LarkExpression>) -> String {
    expressions
      .into_iter()
      .filter_map(|expression| match expression {
        LarkExpression::Empty => Some("\"\"".into()),
        LarkExpression::Never => None,
        LarkExpression::Text(text) => Some(text),
      })
      .collect::<Vec<String>>()
      .join(" | ")
  }

  fn character(character: char) -> String {
    match character {
      '\t' => "\\t".into(),
      '\n' => "\\n".into(),
      '\r' => "\\r".into(),
      '-' | '[' | '\\' | ']' | '^' => Self::hex(character),
      ' ' => character.into(),
      character if character.is_ascii_graphic() => character.into(),
      character => Self::hex(character),
    }
  }

  fn class(class: &hir::ClassUnicode) -> String {
    let mut negated = class.clone();

    negated.negate();

    let (negation, ranges) = if negated.ranges().len() < class.ranges().len() {
      ("^", negated.ranges())
    } else {
      ("", class.ranges())
    };

    let items = ranges
      .iter()
      .map(|range| {
        if range.start() == range.end() {
          Self::character(range.start())
        } else {
          format!(
            "{}-{}",
            Self::character(range.start()),
            Self::character(range.end())
          )
        }
      })
      .collect::<String>();

    format!("[{negation}{items}]")
  }

  fn expression(
    &self,
    expression: &Expression<'src>,
    end: bool,
  ) -> LarkExpression {
    match expression {
      Expression::Annotated { expression, .. }
      | Expression::Field { expression, .. } => {
        self.expression(expression, end)
      }
      Expression::Choice(expressions) => LarkExpression::choice(
        &expressions
          .iter()
          .map(|expression| self.expression(expression, end))
          .collect::<Vec<LarkExpression>>(),
      ),
      Expression::Eof(_) if end => LarkExpression::Empty,
      Expression::Eof(_) => LarkExpression::Never,
      Expression::Literal(token) => {
        LarkExpression::Text(self.terminal(quote(&token.unescape(), '"')))
      }
      Expression::Name(token) if self.context.rule(token.text).is_some() => {
        LarkExpression::Text(Self::name("r", token.text))
      }
      Expression::Name(token) => {
        LarkExpression::Text(self.terminal(Self::name("t", token.text)))
      }
      Expression::Repetition {
        expression,
        operator,
      } => self.expression(expression, false).repeat(operator.text),
      Expression::Sequence(expressions) => LarkExpression::sequence(
        expressions
          .iter()
          .enumerate()
          .map(|(i, expression)| {
            self.expression(expression, end && i + 1 == expressions.len())
          })
          .collect(),
      ),
    }
  }

  fn hex(character: char) -> String {
    let code = u32::from(character);

    if code <= 0xff {
      format!("\\x{code:02X}")
    } else if code <= 0xffff {
      format!("\\u{code:04X}")
    } else {
      format!("\\U{code:08X}")
    }
  }

  fn name(prefix: &str, name: &str) -> String {
    format!("{prefix}-{}", name.replace('_', "-"))
  }

  fn operators(
    &self,
    rule: &Rule<'src>,
    fixities: &[Fixity],
  ) -> LarkExpression {
    let operators = rule
      .alternatives
      .iter()
      .filter_map(|alternative| {
        let (fixity, _) = alternative.precedence()?;

        if !fixities.contains(&fixity) {
          return None;
        }

        let elements =
          fixity.operator(alternative.expression.elements(), rule.name.text)?;

        Some(LarkExpression::sequence(
          elements
            .iter()
            .map(|element| self.expression(element, false))
            .collect(),
        ))
      })
      .collect::<Vec<LarkExpression>>();

    LarkExpression::choice(&operators)
  }

  fn pattern(
    token: &TokenDeclaration,
    keywords: &[&str],
  ) -> Result<String, &'static str> {
    let hir = regex_syntax::parse(token.regex.contents())
      .map_err(|_| "invalid regexes")?;

    let pattern = Self::regex(&hir)?;

    if keywords.is_empty() {
      return Ok(pattern);
    }

    Self::subtract(&hir, keywords)?.ok_or("tokens that only match keywords")
  }

  fn regex(hir: &hir::Hir) -> Result<String, &'static str> {
    match hir.kind() {
      hir::HirKind::Alternation(alternatives) => Ok(format!(
        "({})",
        alternatives
          .iter()
          .map(Self::regex)
          .collect::<Result<Vec<String>, &str>>()?
          .join(" | ")
      )),
      hir::HirKind::Capture(capture) => Self::regex(&capture.sub),
      hir::HirKind::Class(hir::Class::Bytes(class)) => class
        .to_unicode_class()
        .map(|class| Self::class(&class))
        .ok_or("non-Unicode regexes"),
      hir::HirKind::Class(hir::Class::Unicode(class)) => Ok(Self::class(class)),
      hir::HirKind::Concat(elements) => Ok(
        elements
          .iter()
          .map(Self::regex)
          .collect::<Result<Vec<String>, &str>>()?
          .join(" "),
      ),
      hir::HirKind::Empty => Ok("\"\"".into()),
      hir::HirKind::Literal(hir::Literal(bytes)) => str::from_utf8(bytes)
        .map(|text| quote(text, '"'))
        .map_err(|_| "non-Unicode regexes"),
      hir::HirKind::Look(_) => Err("anchors or word boundaries"),
      hir::HirKind::Repetition(repetition) => Self::repetition(repetition),
    }
  }

  fn repetition(repetition: &hir::Repetition) -> Result<String, &'static str> {
    if !repetition.greedy {
      return Err("lazy repetitions");
    }

    let mut sub = &repetition.sub;

    while let hir::HirKind::Capture(capture) = sub.kind() {
      sub = &capture.sub;
    }

    let operand = if matches!(sub.kind(), hir::HirKind::Concat(_)) {
      format!("({})", Self::regex(sub)?)
    } else {
      Self::regex(sub)?
    };

    let operator = match (repetition.min, repetition.max) {
      (0, None) => "*".into(),
      (1, None) => "+".into(),
      (0, Some(1)) => "?".into(),
      (min, None) => format!("{{{min},}}"),
      (min, Some(max)) if min == max => format!("{{{min}}}"),
      (min, Some(max)) => format!("{{{min},{max}}}"),
    };

    Ok(format!("{operand}{operator}"))
  }

  fn step(head: &hir::Hir, tail: &hir::Hir) -> Result<String, &'static str> {
    let head = Self::regex(head)?;

    if matches!(tail.kind(), hir::HirKind::Empty) {
      Ok(head)
    } else {
      Ok(format!("{head} {}", Self::regex(tail)?))
    }
  }

  fn subtract(
    hir: &hir::Hir,
    keywords: &[&str],
  ) -> Result<Option<String>, &'static str> {
    if keywords.is_empty() {
      return Self::regex(hir).map(Some);
    }

    let mut alternatives = Vec::new();

    if hir.nullable() && !keywords.contains(&"") {
      alternatives.push("\"\"".to_string());
    }

    let firsts = keywords
      .iter()
      .filter_map(|keyword| keyword.chars().next())
      .collect::<BTreeSet<char>>();

    for &first in &firsts {
      let derivative = hir.derivative(first);

      if derivative.fails() {
        continue;
      }

      let rest = keywords
        .iter()
        .filter_map(|keyword| keyword.strip_prefix(first))
        .collect::<Vec<&str>>();

      if let Some(tail) = Self::subtract(&derivative, &rest)? {
        alternatives.push(format!("{} {tail}", quote(&first.to_string(), '"')));
      }
    }

    let firsts = hir::ClassUnicode::new(
      firsts
        .into_iter()
        .map(|first| hir::ClassUnicodeRange::new(first, first)),
    );

    for mut block in hir.blocks() {
      block.difference(&firsts);

      let Some(range) = block.ranges().first() else {
        continue;
      };

      let derivative = hir.derivative(range.start());

      alternatives.push(Self::step(
        &hir::Hir::class(hir::Class::Unicode(block)),
        &derivative,
      )?);
    }

    if alternatives.is_empty() {
      Ok(None)
    } else {
      Ok(Some(format!("({})", alternatives.join(" | "))))
    }
  }

  fn terminal(&self, text: String) -> String {
    if self.trivia.is_empty() {
      text
    } else {
      format!("{text} ws")
    }
  }
}

impl Emit for GbnfGrammar<'_, '_> {
  fn emit(
    context: &Context<'_, '_>,
    language: &Language,
  ) -> Result<Vec<Artifact>, Vec<Diagnostic>> {
    let grammar = context.grammar();

    if let Some(mode) = grammar.modes.first() {
      return Err(vec![Diagnostic::new(
        "cannot export grammars with lexer modes to GBNF",
        mode.range(),
      )]);
    }

    let mut patterns = Vec::new();

    let mut diagnostics = Vec::new();

    for token in &grammar.tokens {
      match Self::pattern(token, &language.keywords(token)) {
        Ok(pattern) => patterns.push(pattern),
        Err(feature) => diagnostics.push(Diagnostic::new(
          format!("cannot export {feature} to GBNF"),
          token.regex.range(),
        )),
      }
    }

    if !diagnostics.is_empty() {
      return Err(diagnostics);
    }

    let trivia = grammar
      .tokens
      .iter()
      .filter(|token| token.trivia)
      .map(|token| Self::name("t", token.name.text))
      .collect();

    Ok(vec![Artifact::new(
      "grammar.gbnf",
      GbnfGrammar {
        context,
        patterns,
        trivia,
      },
    )])
  }
}

impl Display for GbnfGrammar<'_, '_> {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    let grammar = self.context.grammar();

    let entry = grammar.entry().map_or(LarkExpression::Empty, |entry| {
      LarkExpression::Text(Self::name("r", entry.name.text))
    });

    let root = if self.trivia.is_empty() {
      entry
    } else {
      LarkExpression::sequence(vec![LarkExpression::Text("ws".into()), entry])
    };

    writeln!(f, "root ::= {}", Self::alternatives(vec![root]))?;

    for rule in &grammar.rules {
      let end = grammar
        .entry()
        .is_some_and(|entry| entry.name.text == rule.name.text);

      let operands = rule
        .alternatives
        .iter()
        .filter(|alternative| !alternative.operator())
        .map(|alternative| self.expression(&alternative.expression, end))
        .collect::<Vec<LarkExpression>>();

      let name = Self::name("r", rule.name.text);

      if !rule.alternatives.iter().any(Alternative::operator) {
        writeln!(f, "{name} ::= {}", Self::alternatives(operands))?;
        continue;
      }

      let operand = Self::name("o", rule.name.text);

      writeln!(
        f,
        "{name} ::= {}",
        Self::alternatives(vec![LarkExpression::sequence(vec![
          LarkExpression::Text(operand.clone()),
          LarkExpression::sequence(vec![
            self.operators(rule, &[Fixity::Left, Fixity::Right]),
            LarkExpression::Text(operand.clone()),
          ])
          .repeat("*"),
        ])])
      )?;

      writeln!(
        f,
        "{operand} ::= {}",
        Self::alternatives(vec![LarkExpression::sequence(vec![
          self.operators(rule, &[Fixity::Prefix]).repeat("*"),
          LarkExpression::choice(&operands),
          self.operators(rule, &[Fixity::Postfix]).repeat("*"),
        ])])
      )?;
    }

    for (token, pattern) in grammar.tokens.iter().zip(&self.patterns) {
      writeln!(f, "{} ::= {pattern}", Self::name("t", token.name.text))?;
    }

    if !self.trivia.is_empty() {
      writeln!(f, "ws ::= ({})*", self.trivia.join(" | "))?;
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use {super::*, indoc::indoc, pretty_assertions::assert_eq};

  #[test]
  fn display() {
    let grammar = Parser::parse(
      r"
        grammar foo;
        token bar = /[a-z]+/;
        trivia baz = /[ \n]+/;
        Qux = Quux eof;
        Quux =
          | Corge: Quux '+' Quux @prec(1, left)
          | Grault: '-' Quux @prec(2, prefix)
          | Garply: Quux '!' @prec(3, postfix)
          | Waldo: bar;
      ",
    )
    .unwrap();

    let context = Context::new(&grammar);

    assert_eq!(
      GbnfGrammar::emit(&context, &Language::new(&context).unwrap()),
      Ok(vec![Artifact::new(
        "grammar.gbnf",
        indoc! {r#"
          root ::= ws r-Qux
          r-Qux ::= r-Quux
          r-Quux ::= o-Quux (("+" ws) o-Quux)*
          o-Quux ::= (("-" ws))* (t-bar ws) (("!" ws))*
          t-bar ::= [a-z]+
          t-baz ::= [\n ]+
          ws ::= (t-baz)*
        "#},
      )]),
    );
  }

  #[test]
  fn keywords() {
    #[track_caller]
    fn case(pattern: &str, keywords: &[&str], expected: Option<&str>) {
      assert_eq!(
        GbnfGrammar::subtract(&regex_syntax::parse(pattern).unwrap(), keywords),
        Ok(expected.map(str::to_string)),
      );
    }

    case(
      "[a-z]+",
      &["if"],
      Some(
        r#"("i" ("" | "f" ([a-z] [a-z]*) | [a-eg-z] [a-z]*) | [a-hj-z] [a-z]*)"#,
      ),
    );
    case(
      "[a-z]*",
      &["a", "ab"],
      Some(r#"("" | "a" ("b" ([a-z] [a-z]*) | [ac-z] [a-z]*) | [b-z] [a-z]*)"#),
    );
    case("a|bc", &["a"], Some(r#"("b" "c")"#));
    case("a", &["a"], None);
  }

  #[test]
  fn regex() {
    #[track_caller]
    fn case(pattern: &str, expected: Result<&str, &str>) {
      assert_eq!(
        GbnfGrammar::regex(&regex_syntax::parse(pattern).unwrap()),
        expected.map(str::to_string),
      );
    }

    case("", Ok(r#""""#));
    case("a|bc", Ok(r#"("a" | "bc")"#));
    case("(ab)*", Ok(r#""ab"*"#));
    case("(a[0-9])+", Ok(r#"("a" [0-9])+"#));
    case("a?b{2}c{2,}d{2,3}", Ok(r#""a"? "b"{2} "c"{2,} "d"{2,3}"#));
    case(".", Ok(r"[^\n]"));
    case(r"[-\]^\\]", Ok(r"[\x2D\x5C-\x5E]"));
    case("(?i)a", Ok("[Aa]"));
    case("(?-u:[a-z])", Ok("[a-z]"));
    case(
      r"[\x00\u{100}\u{1F600}é]",
      Ok(r"[\x00\xE9\u0100\U0001F600]"),
    );
    case("^a", Err("anchors or word boundaries"));
    case("a*?", Err("lazy repetitions"));
  }
}
