use super::*;

define_lint! {
  AmbiguousAlternativesLint {
    severity: Error,
  }
}

impl AmbiguousAlternativesLint {
  fn ambiguous(alternatives: &[(Range<usize>, Sequences)]) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();

    for (i, (range, later)) in alternatives.iter().enumerate() {
      let conflict =
        alternatives[..i].iter().find_map(|(earlier, sequences)| {
          Lookahead::overlap(sequences, later).map(|example| (earlier, example))
        });

      if let Some((earlier, example)) = conflict {
        diagnostics.push(
          Diagnostic::new(
            format!(
              "ambiguous alternatives: both can begin with `{}`",
              example.join(" ")
            ),
            range.clone(),
          )
          .label("conflicting alternative", earlier.clone()),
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

      diagnostics.extend(Self::ambiguous(&alternatives));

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

              diagnostics.extend(Self::ambiguous(&alternatives));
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
    AnalyzerTest::new(
      "grammar foo; token bar = /baz/; Qux = Quux: bar '(' | Corge: bar;",
    )
    .run();
  }

  #[test]
  fn labeled_alternatives() {
    AnalyzerTest::new(
      "grammar foo; Bar = Baz: 'qux' 'quux' | Corge: 'qux' 'quux';",
    )
    .error(
      "ambiguous alternatives: both can begin with `'qux' 'quux'`",
      39..58,
    )
    .label("conflicting alternative", 19..36)
    .run();
  }

  #[test]
  fn nested_choice() {
    AnalyzerTest::new("grammar foo; Bar = ('baz' | 'baz') 'qux';")
      .error(
        "ambiguous alternatives: both can begin with `'baz' 'qux'`",
        28..33,
      )
      .label("conflicting alternative", 20..25)
      .run();
  }
}
