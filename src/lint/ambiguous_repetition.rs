use super::*;

define_lint! {
  AmbiguousRepetitionLint {
    severity: Error,
  }
}

impl AmbiguousRepetitionLint {
  fn run(context: &Context) -> Vec<Diagnostic> {
    let lookahead = context.lookahead();

    let mut diagnostics = Vec::new();

    let mut greedy = HashSet::new();

    for rule in &context.grammar().rules {
      rule.walk(&mut |expression| {
        if let Expression::Annotated {
          annotations,
          expression,
        } = expression
          && annotations.has(AnnotationKind::Greedy)
          && let Expression::Repetition { operator, .. } = &**expression
        {
          greedy.insert(operator.offset);
        }
      });
    }

    for rule in &context.grammar().rules {
      if !context.well_formed(rule) {
        continue;
      }

      let continuation = lookahead.continuation(rule);

      for alternative in &rule.alternatives {
        lookahead.walk(
          &alternative.expression,
          &continuation,
          &mut |expression, continuation| {
            let Expression::Repetition {
              expression: inner,
              operator,
            } = expression
            else {
              return;
            };

            if greedy.contains(&operator.offset) {
              return;
            }

            let matching = Lookahead::concat(
              &lookahead.first(inner),
              &lookahead.repeat(expression, continuation),
            );

            if let Some(example) = Lookahead::overlap(&matching, continuation) {
              let example = lookahead.display(example);

              diagnostics.push(
                Diagnostic::new(
                  format!(
                    "ambiguous `{}`: matching and skipping can both begin with `{example}`",
                    operator.text,
                  ),
                  expression.range(),
                )
                .help(format!(
                  "add `@greedy` after it to match whenever possible, or change the grammar so that what follows can't begin with `{example}`"
                )),
              );
            }
          },
        );
      }
    }

    diagnostics
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn distinguished_by_second_token() {
    AnalyzerTest::new("grammar foo; Bar = 'baz'* 'baz' 'qux';").run();
  }

  #[test]
  fn greedy() {
    AnalyzerTest::new("grammar foo; Bar = ('baz' 'qux')* @greedy 'baz' 'qux';")
      .run();
  }

  #[test]
  fn optional() {
    AnalyzerTest::new("grammar foo; Bar = ('baz'?)? 'qux' 'quux';")
      .error(
        "ambiguous `?`: matching and skipping can both begin with `'qux' 'quux'`",
        20..28,
      )
      .help("add `@greedy` after it to match whenever possible, or change the grammar so that what follows can't begin with `'qux' 'quux'`")
      .run();
  }

  #[test]
  fn star() {
    AnalyzerTest::new("grammar foo; Bar = ('baz' 'qux')* 'baz' 'qux';")
      .error(
        "ambiguous `*`: matching and skipping can both begin with `'baz' 'qux'`",
        20..33,
      )
      .help("add `@greedy` after it to match whenever possible, or change the grammar so that what follows can't begin with `'baz' 'qux'`")
      .run();
  }
}
