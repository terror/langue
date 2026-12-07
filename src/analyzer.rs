use super::*;

pub(crate) struct Analyzer {
  diagnostics: Vec<Diagnostic>,
}

impl Analyzer {
  fn ambiguous(&mut self, alternatives: &[(Range<usize>, Sequences)]) {
    for (i, (range, later)) in alternatives.iter().enumerate() {
      let example = alternatives[..i]
        .iter()
        .find_map(|(_, earlier)| Self::overlap(earlier, later));

      if let Some(example) = example {
        self.diagnostics.push(Diagnostic::error(
          format!(
            "ambiguous alternatives: both can begin with `{}`",
            example.join(" ")
          ),
          range.clone(),
        ));
      }
    }
  }

  pub(crate) fn analyze(grammar: &Grammar) -> Vec<Diagnostic> {
    let mut analyzer = Self {
      diagnostics: Vec::new(),
    };

    let mut symbols = grammar
      .rules
      .iter()
      .map(|rule| rule.name)
      .chain(grammar.tokens.iter().map(|token| token.name))
      .collect::<Vec<Token>>();

    symbols.sort_by_key(|symbol| symbol.offset);

    analyzer.duplicates(&grammar.kinds);
    analyzer.duplicates(&symbols);
    analyzer.undefined(&symbols, &grammar.rules);
    analyzer.unused(&grammar.rules);

    analyzer.annotations(grammar);
    analyzer.labels(&grammar.rules);
    analyzer.precedence(&grammar.rules);

    let nullable = Self::nullable(&grammar.rules);

    analyzer.left_recursion(&grammar.rules, &nullable);

    for rule in &grammar.rules {
      for alternative in &rule.alternatives {
        analyzer.repetitions(&alternative.expression, &nullable);
      }
    }

    if analyzer
      .diagnostics
      .iter()
      .all(|diagnostic| diagnostic.severity != Severity::Error)
    {
      analyzer.conflicts(&grammar.rules);
    }

    analyzer.diagnostics
  }

  fn annotations(&mut self, grammar: &Grammar) {
    let kinds = grammar
      .kinds
      .iter()
      .map(|kind| kind.text)
      .collect::<HashSet<&str>>();

    for annotation in grammar.annotations() {
      let name = annotation.name.text;

      if !matches!(
        name,
        "def" | "entry" | "highlight" | "prec" | "ref" | "scope"
      ) {
        self.diagnostics.push(Diagnostic::error(
          format!("unknown annotation `{name}`"),
          annotation.name.range(),
        ));
      }

      if matches!(name, "def" | "ref")
        && let Some(argument) = annotation.arguments.first()
      {
        for kind in argument {
          if !kinds.contains(kind.text) {
            self.diagnostics.push(Diagnostic::error(
              format!("undefined kind `{}`", kind.text),
              kind.range(),
            ));
          }
        }
      }
    }
  }

  fn conflicts(&mut self, rules: &[Rule]) {
    let lookahead = Lookahead::new(rules);

    for rule in rules {
      let continuation = lookahead.continuation(rule);

      let alternatives = rule
        .alternatives
        .iter()
        .filter(|alternative| alternative.annotations.is_empty())
        .map(|alternative| {
          let range = alternative.expression.range();

          (
            alternative.label.map_or(range.start, |label| label.offset)
              ..range.end,
            Lookahead::concat(
              &lookahead.first(&alternative.expression),
              &continuation,
            ),
          )
        })
        .collect::<Vec<(Range<usize>, Sequences)>>();

      self.ambiguous(&alternatives);

      for alternative in &rule.alternatives {
        lookahead.walk(
          &alternative.expression,
          &continuation,
          &mut |expression, continuation| {
            match expression {
              Expression::Choice(expressions) => {
                let alternatives = expressions
                  .iter()
                  .map(|expression| {
                    (
                      expression.range(),
                      Lookahead::concat(
                        &lookahead.first(expression),
                        continuation,
                      ),
                    )
                  })
                  .collect::<Vec<(Range<usize>, Sequences)>>();

                self.ambiguous(&alternatives);
              }
              Expression::Repetition {
                expression: inner,
                operator,
              } => {
                let repeat = if operator.kind == TokenKind::Question {
                  continuation.clone()
                } else {
                  Lookahead::concat(&lookahead.first(expression), continuation)
                };

                let matching =
                  Lookahead::concat(&lookahead.first(inner), &repeat);

                if let Some(example) = Self::overlap(&matching, continuation) {
                  self.diagnostics.push(Diagnostic::error(
                    format!(
                      "ambiguous `{}`: matching and skipping can both begin with `{}`",
                      operator.text,
                      example.join(" "),
                    ),
                    expression.range(),
                  ));
                }
              }
              _ => {}
            }
          },
        );
      }
    }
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

  fn labels(&mut self, rules: &[Rule]) {
    for rule in rules {
      let mut fields = HashMap::new();

      for alternative in &rule.alternatives {
        let Some(label) = alternative.label else {
          continue;
        };

        let expected = fields
          .entry(label.text)
          .or_insert_with(|| alternative.expression.fields());

        if *expected != alternative.expression.fields() {
          self.diagnostics.push(Diagnostic::error(
            format!(
              "alternatives labeled `{}` must have the same fields",
              label.text
            ),
            label.range(),
          ));
        }
      }
    }
  }

  fn left_recursion(&mut self, rules: &[Rule], nullable: &HashSet<&str>) {
    let edges = rules
      .iter()
      .map(|rule| {
        (
          rule.name.text,
          rule
            .alternatives
            .iter()
            .filter(|alternative| alternative.annotations.is_empty())
            .flat_map(|alternative| alternative.expression.leftmost(nullable))
            .map(|reference| reference.text)
            .collect::<Vec<&str>>(),
        )
      })
      .collect::<HashMap<&str, Vec<&str>>>();

    for rule in rules {
      let mut visited = HashSet::new();

      let mut stack = edges.get(rule.name.text).cloned().unwrap_or_default();

      while let Some(name) = stack.pop() {
        if name == rule.name.text {
          self.diagnostics.push(Diagnostic::error(
            format!("rule `{name}` is left-recursive"),
            rule.name.range(),
          ));
          break;
        }

        if visited.insert(name)
          && let Some(next) = edges.get(name)
        {
          stack.extend(next);
        }
      }
    }
  }

  fn nullable<'src>(rules: &[Rule<'src>]) -> HashSet<&'src str> {
    let mut nullable = HashSet::new();

    loop {
      let count = nullable.len();

      for rule in rules {
        if rule.nullable(&nullable) {
          nullable.insert(rule.name.text);
        }
      }

      if nullable.len() == count {
        return nullable;
      }
    }
  }

  fn overlap<'a, 'src>(
    a: &'a Sequences<'src>,
    b: &'a Sequences<'src>,
  ) -> Option<&'a Vec<&'src str>> {
    a.iter().find_map(|a| {
      b.iter()
        .find(|b| a.starts_with(b) || b.starts_with(a))
        .map(|b| if a.len() < b.len() { a } else { b })
    })
  }

  fn precedence(&mut self, rules: &[Rule]) {
    for rule in rules {
      let recursive = |expression: &Expression| {
        expression
          .reference()
          .is_some_and(|reference| reference.text == rule.name.text)
      };

      for alternative in &rule.alternatives {
        for annotation in &alternative.annotations {
          if alternative.label.is_none() {
            self.diagnostics.push(Diagnostic::error(
              "`@prec` alternative must be labeled",
              annotation.name.range(),
            ));
          }

          let arguments = match annotation.arguments.as_slice() {
            [precedence, associativity] => matches!(
              (precedence.as_slice(), associativity.as_slice()),
              ([precedence], [associativity])
                if precedence.kind == TokenKind::Number
                  && matches!(associativity.keyword(), Some("left" | "right"))
            ),
            _ => false,
          };

          if !arguments {
            self.diagnostics.push(Diagnostic::error(
              "`@prec` arguments must be a precedence and `left` or `right`",
              annotation.name.range(),
            ));
          }

          let infix = match &alternative.expression {
            Expression::Sequence(elements) => matches!(
              elements.as_slice(),
              [lhs, _, rhs] if recursive(lhs) && recursive(rhs)
            ),
            _ => false,
          };

          if !infix {
            self.diagnostics.push(Diagnostic::error(
              format!(
                "`@prec` alternative must have the form `{0} operator {0}`",
                rule.name.text
              ),
              annotation.name.range(),
            ));
          }
        }
      }
    }
  }

  fn repetitions(&mut self, expression: &Expression, nullable: &HashSet<&str>) {
    expression.walk(&mut |expression| {
      if let Expression::Repetition {
        expression,
        operator,
      } = expression
        && operator.kind != TokenKind::Question
        && expression.nullable(nullable)
      {
        self.diagnostics.push(Diagnostic::error(
          "repeated expression can match empty input",
          operator.range(),
        ));
      }
    });
  }

  fn undefined(&mut self, symbols: &[Token], rules: &[Rule]) {
    let symbols = symbols
      .iter()
      .map(|symbol| symbol.text)
      .collect::<HashSet<&str>>();

    for reference in rules.iter().flat_map(Rule::references) {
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
      for reference in rule.references() {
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
      "grammar foo; kind bar: hoisted; token bar = /baz/; Qux = Quux: corge:bar* @ref(bar) 'grault'?;",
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
      "grammar foo; token Bar = /baz/; Bar = 'qux';",
      &[Diagnostic::error("duplicate definition of `Bar`", 32..35)],
    );

    case(
      "grammar foo; Bar @baz = 'qux';",
      &[Diagnostic::error("unknown annotation `baz`", 18..21)],
    );

    case(
      "grammar foo; token bar = /baz/ @qux;",
      &[Diagnostic::error("unknown annotation `qux`", 32..35)],
    );

    case(
      "grammar foo; token bar = /baz/; Qux = bar @ref(quux);",
      &[Diagnostic::error("undefined kind `quux`", 47..51)],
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
      "grammar foo; token bar = /baz/; Qux = Quux: corge:bar | Quux: 'grault' (corge:bar)* | Garply: 'waldo';",
      &[],
    );

    case(
      "grammar foo; token bar = /baz/; Qux = Quux: corge:bar | Quux: grault:bar;",
      &[Diagnostic::error(
        "alternatives labeled `Quux` must have the same fields",
        56..60,
      )],
    );

    case(
      "grammar foo; Bar = Baz: Bar '+' Bar @prec(1, left) | Qux: 'quux';",
      &[],
    );

    case(
      "grammar foo; Bar = Bar '+' Bar @prec(1, left) | 'baz';",
      &[Diagnostic::error(
        "`@prec` alternative must be labeled",
        32..36,
      )],
    );

    case(
      "grammar foo; Bar = Baz: Bar '+' Bar @prec(left) | 'qux';",
      &[Diagnostic::error(
        "`@prec` arguments must be a precedence and `left` or `right`",
        37..41,
      )],
    );

    case(
      "grammar foo; Bar = Baz: '+' Bar @prec(1, left) | 'qux';",
      &[Diagnostic::error(
        "`@prec` alternative must have the form `Bar operator Bar`",
        33..37,
      )],
    );

    case(
      "grammar foo; Bar = Bar 'baz' | 'qux';",
      &[Diagnostic::error("rule `Bar` is left-recursive", 13..16)],
    );

    case(
      "grammar foo; Bar = 'baz'? Qux; Qux = Bar 'quux';",
      &[
        Diagnostic::error("rule `Bar` is left-recursive", 13..16),
        Diagnostic::error("rule `Qux` is left-recursive", 31..34),
      ],
    );

    case(
      "grammar foo; token bar = /baz/; Qux = Quux: bar '(' | Corge: bar;",
      &[],
    );

    case(
      "grammar foo; Bar = Baz: 'qux' 'quux' | Corge: 'qux' 'quux';",
      &[Diagnostic::error(
        "ambiguous alternatives: both can begin with `'qux' 'quux'`",
        39..58,
      )],
    );

    case(
      "grammar foo; Bar = ('baz' | 'baz') 'qux';",
      &[Diagnostic::error(
        "ambiguous alternatives: both can begin with `'baz' 'qux'`",
        28..33,
      )],
    );

    case(
      "grammar foo; Bar = ('baz'?)? 'qux' 'quux';",
      &[Diagnostic::error(
        "ambiguous `?`: matching and skipping can both begin with `'qux' 'quux'`",
        20..28,
      )],
    );

    case(
      "grammar foo; Bar = ('baz' 'qux')* 'baz' 'qux';",
      &[Diagnostic::error(
        "ambiguous `*`: matching and skipping can both begin with `'baz' 'qux'`",
        20..33,
      )],
    );

    case(
      "grammar foo; Bar = 'baz'; Qux = 'quux';",
      &[Diagnostic::warning("unused rule `Qux`", 26..29)],
    );
  }
}
