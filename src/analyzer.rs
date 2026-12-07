use super::*;

pub(crate) struct Analyzer {
  diagnostics: Vec<Diagnostic>,
}

impl Analyzer {
  pub(crate) fn analyze(grammar: &Grammar) -> Vec<Diagnostic> {
    let mut analyzer = Self {
      diagnostics: Vec::new(),
    };

    let mut symbols = grammar
      .rules
      .iter()
      .map(|rule| rule.name)
      .chain(grammar.tokens.iter().copied())
      .collect::<Vec<Token>>();

    symbols.sort_by_key(|symbol| symbol.offset);

    analyzer.duplicates(&grammar.kinds);
    analyzer.duplicates(&symbols);
    analyzer.undefined(&symbols, &grammar.rules);
    analyzer.unused(&grammar.rules);

    let nullable = Self::nullable(&grammar.rules);

    for rule in &grammar.rules {
      analyzer.repetitions(&rule.body, &nullable);
    }

    analyzer.diagnostics
  }

  fn duplicates(&mut self, names: &[Token]) {
    let mut seen = HashSet::new();

    for name in names {
      if !seen.insert(name.text) {
        self.diagnostics.push(Diagnostic::error(
          format!("duplicate definition of `{}`", name.text),
          name.range(),
        ));
      }
    }
  }

  fn nullable<'src>(rules: &[Rule<'src>]) -> HashSet<&'src str> {
    let mut nullable = HashSet::new();

    loop {
      let count = nullable.len();

      for rule in rules {
        if rule.body.nullable(&nullable) {
          nullable.insert(rule.name.text);
        }
      }

      if nullable.len() == count {
        return nullable;
      }
    }
  }

  fn repetitions(&mut self, expression: &Expression, nullable: &HashSet<&str>) {
    match expression {
      Expression::Atom(_) => {}
      Expression::Choice(expressions) | Expression::Sequence(expressions) => {
        for expression in expressions {
          self.repetitions(expression, nullable);
        }
      }
      Expression::Repetition {
        expression,
        operator,
      } => {
        if operator.kind != TokenKind::Question && expression.nullable(nullable)
        {
          self.diagnostics.push(Diagnostic::error(
            "repeated expression can match empty input",
            operator.range(),
          ));
        }

        self.repetitions(expression, nullable);
      }
    }
  }

  fn undefined(&mut self, symbols: &[Token], rules: &[Rule]) {
    let symbols = symbols
      .iter()
      .map(|symbol| symbol.text)
      .collect::<HashSet<&str>>();

    for reference in rules.iter().flat_map(|rule| rule.body.references()) {
      if !symbols.contains(reference.text) {
        self.diagnostics.push(Diagnostic::error(
          format!("undefined rule or token `{}`", reference.text),
          reference.range(),
        ));
      }
    }
  }

  fn unused(&mut self, rules: &[Rule]) {
    let Some(entry) = rules.first() else {
      return;
    };

    let rules_by_name = rules
      .iter()
      .map(|rule| (rule.name.text, rule))
      .collect::<HashMap<&str, &Rule>>();

    let mut reachable = HashSet::from([entry.name.text]);

    let mut stack = vec![entry];

    while let Some(rule) = stack.pop() {
      for reference in rule.body.references() {
        if let Some(&referenced) = rules_by_name.get(reference.text)
          && reachable.insert(reference.text)
        {
          stack.push(referenced);
        }
      }
    }

    for rule in rules {
      if !reachable.contains(rule.name.text) {
        self.diagnostics.push(Diagnostic::warning(
          format!("unused rule `{}`", rule.name.text),
          rule.name.range(),
        ));
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn analyze() {
    #[track_caller]
    fn case(source: &str, expected: &[Diagnostic]) {
      assert_eq!(Analyzer::analyze(&Parser::parse(source).unwrap()), expected);
    }

    case(
      "grammar foo; kind bar: hoisted; token bar = /baz/; Qux = Quux: corge:bar* @grault(garply) (bar?)?;",
      &[],
    );

    case(
      "grammar foo; kind bar: hoisted; kind bar: sequential;",
      &[Diagnostic::error("duplicate definition of `bar`", 37..40)],
    );

    case(
      "grammar foo; token bar = /baz/; trivia bar = /qux/;",
      &[Diagnostic::error("duplicate definition of `bar`", 39..42)],
    );

    case(
      "grammar foo; token Bar = /baz/; Bar = Bar;",
      &[Diagnostic::error("duplicate definition of `Bar`", 32..35)],
    );

    case(
      "grammar foo; Bar = baz;",
      &[Diagnostic::error("undefined rule or token `baz`", 19..22)],
    );

    case("grammar foo; Bar = Baz; Baz = Qux; Qux = 'quux';", &[]);

    case(
      "grammar foo; Bar = ('baz'?)*;",
      &[Diagnostic::error(
        "repeated expression can match empty input",
        27..28,
      )],
    );

    case(
      "grammar foo; Bar = Baz+; Baz = 'qux'?;",
      &[Diagnostic::error(
        "repeated expression can match empty input",
        22..23,
      )],
    );

    case(
      "grammar foo; Bar = 'baz'; Qux = Qux;",
      &[Diagnostic::warning("unused rule `Qux`", 26..29)],
    );
  }
}
