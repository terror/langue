use super::*;

define_lint! {
  DuplicateOperatorLint {
    severity: Error,
  }
}

impl DuplicateOperatorLint {
  fn run(context: &Context) -> Vec<Diagnostic> {
    let lookahead = context.lookahead();

    let mut diagnostics = Vec::new();

    for rule in &context.grammar().rules {
      let continuation = lookahead.continuation(rule);

      let operators = rule
        .alternatives
        .iter()
        .filter_map(|alternative| {
          let (fixity, precedence) = alternative.precedence()?;

          let elements = alternative.expression.elements();

          let operator = fixity.operator(elements, rule.name.text)?;

          let continuation = match fixity {
            Fixity::Postfix => continuation.clone(),
            Fixity::Left | Fixity::Prefix | Fixity::Right => {
              lookahead.first(elements.last()?)
            }
          };

          let (sequences, _) = lookahead.sequence(operator, &continuation);

          Some((
            alternative.range(),
            fixity == Fixity::Prefix,
            precedence,
            sequences,
          ))
        })
        .collect::<Vec<(Range<usize>, bool, u32, Sequences)>>();

      for (i, (range, prefix, precedence, sequences)) in
        operators.iter().enumerate()
      {
        let shadowing = operators[..i].iter().find(
          |(_, earlier_prefix, earlier_precedence, earlier_sequences)| {
            earlier_prefix == prefix
              && (*prefix || earlier_precedence >= precedence)
              && sequences.is_subset(earlier_sequences)
          },
        );

        if let Some((earlier, ..)) = shadowing {
          diagnostics.push(
            Diagnostic::new("operator can never match", range.clone())
              .label("shadowing operator", earlier.clone()),
          );
        }
      }
    }

    diagnostics
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn higher_precedence() {
    AnalyzerTest::new(
      "grammar foo; Bar = Baz: Bar '!' @prec(1, postfix) | Qux: Bar '!' @prec(2, postfix) | 'quux';",
    )
    .run();
  }

  #[test]
  fn shadowed() {
    #[track_caller]
    fn case(text: &str, range: Range<usize>, earlier: Range<usize>) {
      AnalyzerTest::new(text)
        .error("operator can never match", range)
        .label("shadowing operator", earlier)
        .run();
    }

    case(
      "grammar foo; Bar = Baz: Bar '!' @prec(1, postfix) | Qux: Bar '!' @prec(1, postfix) | 'quux';",
      52..64,
      19..31,
    );
    case(
      "grammar foo; Bar = Baz: '-' Bar @prec(2, prefix) | Qux: '-' Bar @prec(1, prefix) | 'quux';",
      51..63,
      19..31,
    );
  }
}
