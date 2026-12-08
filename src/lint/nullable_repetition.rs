use super::*;

define_lint! {
  NullableRepetitionLint {
    severity: Error,
  }
}

impl NullableRepetitionLint {
  fn run(context: &Context) -> Vec<Diagnostic> {
    context
      .grammar()
      .rules
      .iter()
      .flat_map(|rule| context.nullable_repetitions(rule))
      .map(|operator| {
        Diagnostic::new(
          "repeated expression can match empty input",
          operator.range(),
        )
      })
      .collect()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn nullable_operand() {
    AnalyzerTest::new("grammar foo; Bar = ('baz'?)*;")
      .error("repeated expression can match empty input", 27..28)
      .run();
  }

  #[test]
  fn nullable_rule() {
    AnalyzerTest::new("grammar foo; Bar = Baz+; Baz = 'qux'?;")
      .error("repeated expression can match empty input", 22..23)
      .error(
        "ambiguous `?`: matching and skipping can both begin with `'qux' end of file`",
        31..37,
      )
      .help("add `@greedy` after it to match whenever possible, or change the grammar so that what follows can't begin with `'qux' end of file`")
      .run();
  }
}
