use super::*;

define_lint! {
  UnproductiveRuleLint {
    severity: Error,
  }
}

impl UnproductiveRuleLint {
  fn productive(
    context: &Context,
    expression: &Expression,
    productive: &HashSet<&str>,
  ) -> bool {
    match expression {
      Expression::Annotated { expression, .. }
      | Expression::Field { expression, .. } => {
        Self::productive(context, expression, productive)
      }
      Expression::Choice(expressions) => expressions
        .iter()
        .any(|expression| Self::productive(context, expression, productive)),
      Expression::Eof(_) | Expression::Literal(_) => true,
      Expression::Name(token) => {
        context.rule(token.text).is_none() || productive.contains(token.text)
      }
      Expression::Repetition {
        expression,
        operator,
      } => {
        operator.kind != TokenKind::Plus
          || Self::productive(context, expression, productive)
      }
      Expression::Sequence(expressions) => expressions
        .iter()
        .all(|expression| Self::productive(context, expression, productive)),
    }
  }

  fn run(context: &Context) -> Vec<Diagnostic> {
    let rules = &context.grammar().rules;

    let mut productive = HashSet::new();

    loop {
      let count = productive.len();

      for rule in rules {
        if rule.alternatives.iter().any(|alternative| {
          Self::productive(context, &alternative.expression, &productive)
        }) {
          productive.insert(rule.name.text);
        }
      }

      if productive.len() == count {
        break;
      }
    }

    rules
      .iter()
      .filter(|rule| !productive.contains(rule.name.text))
      .map(|rule| {
        let name = rule.name.text;

        Diagnostic::new(
          format!("rule `{name}` can never match"),
          rule.name.range(),
        )
        .help(format!(
          "every alternative of `{name}` needs a rule that can never match, such as `{name}` itself; add an alternative without one, or make the recursion optional with `?` or `*`"
        ))
      })
      .collect()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn productive() {
    AnalyzerTest::new(
      "grammar foo; token bar = /bar/; Baz = bar Qux; Qux = 'quux' Baz?;",
    )
    .run();
  }

  #[test]
  fn unproductive() {
    #[track_caller]
    fn case(text: &str) {
      AnalyzerTest::new(text)
        .error("rule `Bar` can never match", 13..16)
        .help("every alternative of `Bar` needs a rule that can never match, such as `Bar` itself; add an alternative without one, or make the recursion optional with `?` or `*`")
        .run();
    }

    case("grammar foo; Bar = 'baz' Bar;");
    case("grammar foo; Bar = 'baz' Bar+;");
  }
}
