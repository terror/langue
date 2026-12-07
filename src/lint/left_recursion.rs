use super::*;

define_lint! {
  LeftRecursionLint {
    severity: Error,
  }
}

impl LeftRecursionLint {
  fn run(context: &Context) -> Vec<Diagnostic> {
    context
      .grammar()
      .rules
      .iter()
      .filter(|rule| context.left_recursive(rule))
      .map(|rule| {
        Diagnostic::new(
          format!("rule `{}` is left-recursive", rule.name.text),
          rule.name.range(),
        )
      })
      .collect()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn direct() {
    AnalyzerTest::new("grammar foo; Bar = Bar 'baz' | 'qux';")
      .error("rule `Bar` is left-recursive", 13..16)
      .run();
  }

  #[test]
  fn indirect_through_nullable_prefix() {
    AnalyzerTest::new("grammar foo; Bar = 'baz'? Qux; Qux = Bar 'quux';")
      .error("rule `Bar` can never match", 13..16)
      .error("rule `Bar` is left-recursive", 13..16)
      .error("rule `Qux` can never match", 31..34)
      .error("rule `Qux` is left-recursive", 31..34)
      .run();
  }
}
