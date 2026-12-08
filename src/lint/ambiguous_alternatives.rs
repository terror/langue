use super::*;

define_lint! {
  AmbiguousAlternativesLint {
    severity: Error,
  }
}

impl AmbiguousAlternativesLint {
  fn ambiguous(
    lookahead: &Lookahead,
    alternatives: &[(Range<usize>, Sequences)],
  ) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();

    for (i, (range, later)) in alternatives.iter().enumerate() {
      let conflict =
        alternatives[..i].iter().find_map(|(earlier, sequences)| {
          Lookahead::overlap(sequences, later).map(|example| (earlier, example))
        });

      if let Some((earlier, example)) = conflict {
        let example = lookahead.display(example);

        diagnostics.push(
          Diagnostic::new(
            format!("ambiguous alternatives: both can begin with `{example}`"),
            range.clone(),
          )
          .label("conflicting alternative", earlier.clone())
          .help("merge the shared beginning into one alternative, such as `a (b | c)` instead of `a b | a c`, or remove one of them"),
        );
      }
    }

    diagnostics
  }

  fn run(context: &Context) -> Vec<Diagnostic> {
    let lookahead = context.lookahead();

    let mut diagnostics = Vec::new();

    for rule in &context.grammar().rules {
      if !context.well_formed(rule) {
        continue;
      }

      let continuation = lookahead.continuation(rule);

      let alternatives = rule
        .alternatives
        .iter()
        .filter(|alternative| !alternative.operator())
        .map(|alternative| {
          (
            alternative.range(),
            Lookahead::concat(
              &lookahead.first(&alternative.expression),
              &continuation,
            ),
          )
        })
        .collect::<Vec<(Range<usize>, Sequences)>>();

      diagnostics.extend(Self::ambiguous(lookahead, &alternatives));

      for alternative in &rule.alternatives {
        lookahead.walk(
          &alternative.expression,
          &continuation,
          &mut |expression, continuation| {
            if let Expression::Choice(expressions) = expression {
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

              diagnostics.extend(Self::ambiguous(lookahead, &alternatives));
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
  use {super::*, indoc::indoc};

  #[test]
  fn distinguished_by_second_token() {
    AnalyzerTest::new(
      "grammar foo; token bar = /baz/; Qux = Quux: bar '(' | Corge: bar;",
    )
    .run();
  }

  #[test]
  fn labeled_alternatives() {
    AnalyzerTest::new(indoc! {"
      grammar foo;
      Bar = Baz: 'qux' 'quux' | Corge: 'qux' 'quux';
            ^^^^^^^^^^^^^^^^^ label: conflicting alternative
                                ^^^^^^^^^^^^^^^^^^^ error: ambiguous alternatives: both can begin with `'qux' 'quux'`
    "})
    .help("merge the shared beginning into one alternative, such as `a (b | c)` instead of `a b | a c`, or remove one of them")
    .run();
  }

  #[test]
  fn nested_choice() {
    AnalyzerTest::new(indoc! {"
      grammar foo;
      Bar = ('baz' | 'baz') 'qux';
             ^^^^^ label: conflicting alternative
                     ^^^^^ error: ambiguous alternatives: both can begin with `'baz' 'qux'`
    "})
    .help("merge the shared beginning into one alternative, such as `a (b | c)` instead of `a b | a c`, or remove one of them")
    .run();
  }
}
