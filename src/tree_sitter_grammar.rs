use super::*;

pub(crate) struct TreeSitterGrammar<'a, 'src> {
  grammar: &'a Grammar<'src>,
  nullable: HashSet<&'src str>,
  rules: HashMap<&'src str, &'a Rule<'src>>,
}

impl<'a, 'src> TreeSitterGrammar<'a, 'src> {
  fn alternative(&self, alternative: &Alternative<'src>) -> Option<String> {
    let expression = self.nonempty(&alternative.expression)?;

    match alternative.annotations.directives().find_map(|directive| {
      match directive {
        Directive::Prec { fixity, precedence } => Some((fixity, precedence)),
        _ => None,
      }
    }) {
      Some((Fixity::Left | Fixity::Postfix, precedence)) => {
        Some(format!("prec.left({precedence}, {expression})"))
      }
      Some((Fixity::Prefix | Fixity::Right, precedence)) => {
        Some(format!("prec.right({precedence}, {expression})"))
      }
      None => {
        let mut greedy = false;

        alternative
          .expression
          .walk(&mut |expression| match expression {
            Expression::Annotated { annotations, .. } => {
              greedy |= annotations.has(AnnotationKind::Greedy);
            }
            Expression::Atom(token) => greedy |= token.text == EOF,
            _ => {}
          });

        Some(if greedy {
          format!("prec.right({expression})")
        } else {
          expression
        })
      }
    }
  }

  fn call(function: &str, mut arguments: Vec<String>) -> String {
    if arguments.len() == 1 {
      arguments.remove(0)
    } else {
      format!("{function}({})", arguments.join(", "))
    }
  }

  fn conflicts(&self) -> Vec<String> {
    let lookahead = Lookahead::new(self.grammar);

    let firsts = |sequences: &Sequences<'src>| {
      sequences
        .iter()
        .filter_map(|sequence| sequence.0.first().copied())
        .collect::<BTreeSet<Terminal>>()
    };

    let mut conflicts = Vec::new();

    for rule in &self.grammar.rules {
      let continuation = lookahead.continuation(rule);

      for alternative in &rule.alternatives {
        let mut conflict = false;

        lookahead.walk(
          &alternative.expression,
          &continuation,
          &mut |expression, continuation| match expression {
            Expression::Choice(expressions) => {
              let mut seen = BTreeSet::new();

              for expression in expressions {
                let firsts = firsts(&Lookahead::concat(
                  &lookahead.first(expression),
                  continuation,
                ));

                conflict |= !seen.is_disjoint(&firsts);

                seen.extend(firsts);
              }
            }
            Expression::Repetition {
              expression: inner, ..
            } => {
              let enter = firsts(&lookahead.first(inner));
              conflict |= !enter.is_disjoint(&firsts(continuation));
            }
            _ => {}
          },
        );

        if conflict {
          let name = match alternative.label {
            Some(label) => label.text.into(),
            None => self.reference(rule.name.text),
          };

          if !conflicts.contains(&name) {
            conflicts.push(name);
          }
        }
      }
    }

    conflicts
  }

  fn expression(&self, expression: &Expression<'src>) -> String {
    match expression {
      Expression::Annotated { expression, .. } => self.expression(expression),
      Expression::Atom(token) if token.text == EOF => "blank()".into(),
      Expression::Atom(token) => match token.kind {
        TokenKind::Literal { .. } => Self::string(&token.unescape()),
        _ if self.nullable.contains(token.text) => {
          format!("optional($.{})", self.reference(token.text))
        }
        _ => format!("$.{}", self.reference(token.text)),
      },
      Expression::Choice(expressions) => Self::call(
        "choice",
        expressions
          .iter()
          .map(|expression| self.expression(expression))
          .collect(),
      ),
      Expression::Field { expression, name } => {
        format!("field('{}', {})", name.text, self.expression(expression))
      }
      Expression::Repetition {
        expression,
        operator,
      } => match self.nonempty(expression) {
        Some(inner) => match operator.kind {
          TokenKind::Plus if !expression.nullable(&self.nullable) => {
            format!("repeat1({inner})")
          }
          TokenKind::Question => format!("optional({inner})"),
          _ => format!("repeat({inner})"),
        },
        None => "blank()".into(),
      },
      Expression::Sequence(expressions) => Self::call(
        "seq",
        expressions
          .iter()
          .map(|expression| self.expression(expression))
          .collect(),
      ),
    }
  }

  fn hidden(rule: &Rule) -> bool {
    rule.annotations.has(AnnotationKind::Inline)
      || rule
        .alternatives
        .iter()
        .all(|alternative| alternative.label.is_some())
  }

  pub(crate) fn new(grammar: &'a Grammar<'src>) -> Self {
    let mut nullable = HashSet::new();

    loop {
      let before = nullable.len();

      for rule in &grammar.rules {
        if rule.nullable(&nullable) {
          nullable.insert(rule.name.text);
        }
      }

      if nullable.len() == before {
        break;
      }
    }

    Self {
      grammar,
      nullable,
      rules: grammar
        .rules
        .iter()
        .map(|rule| (rule.name.text, rule))
        .collect(),
    }
  }

  fn nonempty(&self, expression: &Expression<'src>) -> Option<String> {
    if !expression.nullable(&self.nullable) {
      return Some(self.expression(expression));
    }

    match expression {
      Expression::Annotated { expression, .. } => self.nonempty(expression),
      Expression::Atom(token) if token.text == EOF => None,
      Expression::Atom(token) => {
        Some(format!("$.{}", self.reference(token.text)))
      }
      Expression::Choice(expressions) => {
        let choices = expressions
          .iter()
          .filter_map(|expression| self.nonempty(expression))
          .collect::<Vec<String>>();

        (!choices.is_empty()).then(|| Self::call("choice", choices))
      }
      Expression::Field { expression, name } => self
        .nonempty(expression)
        .map(|inner| format!("field('{}', {inner})", name.text)),
      Expression::Repetition {
        expression,
        operator,
      } => self.nonempty(expression).map(|inner| {
        if operator.kind == TokenKind::Question {
          inner
        } else {
          format!("repeat1({inner})")
        }
      }),
      Expression::Sequence(expressions) => {
        let choices = (0..expressions.len())
          .filter_map(|i| {
            let first = self.nonempty(&expressions[i])?;

            Some(Self::call(
              "seq",
              iter::once(first)
                .chain(
                  expressions[i + 1..]
                    .iter()
                    .map(|expression| self.expression(expression)),
                )
                .collect(),
            ))
          })
          .collect::<Vec<String>>();

        (!choices.is_empty()).then(|| Self::call("choice", choices))
      }
    }
  }

  fn reference(&self, name: &str) -> String {
    match self.rules.get(name) {
      Some(rule) if Self::hidden(rule) => format!("_{name}"),
      _ => name.into(),
    }
  }

  fn rule(f: &mut Formatter, name: &str, choices: Vec<String>) -> fmt::Result {
    let body = Self::call("choice", choices);

    writeln!(f)?;

    if body.starts_with('\'') {
      writeln!(f, "    {name}: $ => prec(0, {body}),")
    } else {
      writeln!(f, "    {name}: $ => {body},")
    }
  }

  fn string(text: &str) -> String {
    let mut string = String::from("'");

    for character in text.chars() {
      match character {
        '\\' => string.push_str("\\\\"),
        '\'' => string.push_str("\\'"),
        '\n' => string.push_str("\\n"),
        '\r' => string.push_str("\\r"),
        '\t' => string.push_str("\\t"),
        _ => string.push(character),
      }
    }

    string.push('\'');

    string
  }
}

impl Display for TreeSitterGrammar<'_, '_> {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    let grammar = self.grammar;

    writeln!(f, "module.exports = grammar({{")?;

    if let Some(name) = grammar.name {
      writeln!(f, "  name: '{}',", name.text)?;
    }

    writeln!(f)?;
    writeln!(f, "  extras: $ => [")?;

    for token in grammar.tokens.iter().filter(|token| token.trivia) {
      writeln!(f, "    $.{},", token.name.text)?;
    }

    writeln!(f, "  ],")?;

    let conflicts = self.conflicts();

    if !conflicts.is_empty() {
      writeln!(f)?;
      writeln!(f, "  conflicts: $ => [")?;

      for conflict in conflicts {
        writeln!(f, "    [$.{conflict}],")?;
      }

      writeln!(f, "  ],")?;
    }

    if let Some(word) = grammar
      .tokens
      .iter()
      .find(|token| token.annotations.has(AnnotationKind::Contextual))
    {
      writeln!(f)?;
      writeln!(f, "  word: $ => $.{},", word.name.text)?;
    }

    writeln!(f)?;
    writeln!(f, "  rules: {{")?;

    if let Some(entry) = grammar.entry() {
      writeln!(
        f,
        "    source_file: $ => {},",
        if self.nullable.contains(entry.name.text) {
          format!("optional($.{})", self.reference(entry.name.text))
        } else {
          format!("$.{}", self.reference(entry.name.text))
        }
      )?;
    }

    let mut labels = Vec::new();

    for rule in &grammar.rules {
      let mut choices = Vec::new();

      for alternative in &rule.alternatives {
        match alternative.label {
          Some(label) => {
            let choice = format!("$.{}", label.text);

            if !choices.contains(&choice) {
              choices.push(choice);
            }

            if !labels.contains(&label.text) {
              labels.push(label.text);
            }
          }
          None => choices.extend(self.alternative(alternative)),
        }
      }

      Self::rule(f, &self.reference(rule.name.text), choices)?;
    }

    for label in labels {
      let choices = grammar
        .rules
        .iter()
        .flat_map(|rule| &rule.alternatives)
        .filter(|alternative| {
          alternative.label.is_some_and(|other| other.text == label)
        })
        .filter_map(|alternative| self.alternative(alternative))
        .collect();

      Self::rule(f, label, choices)?;
    }

    for token in &grammar.tokens {
      writeln!(f)?;
      writeln!(f, "    {}: $ => {},", token.name.text, token.regex.text)?;
    }

    writeln!(f, "  }},")?;
    writeln!(f, "}});")
  }
}
