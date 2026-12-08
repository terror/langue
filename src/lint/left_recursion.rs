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
        let name = rule.name.text;

        Diagnostic::new(
          format!("rule `{name}` is left-recursive"),
          rule.name.range(),
        )
        .help(format!(
          "use repetition, such as `Item (',' Item)*`, or for an operator, label the alternative and add `@prec`, such as `Add: lhs:{name} '+' rhs:{name} @prec(1, left)`"
        ))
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
      .help("use repetition, such as `Item (',' Item)*`, or for an operator, label the alternative and add `@prec`, such as `Add: lhs:Bar '+' rhs:Bar @prec(1, left)`")
      .run();
  }

  #[test]
  fn indirect_through_nullable_prefix() {
    AnalyzerTest::new("grammar foo; Bar = 'baz'? Qux; Qux = Bar 'quux';")
      .error("rule `Bar` can never match", 13..16)
      .help("every alternative of `Bar` needs a rule that can never match, such as `Bar` itself; add an alternative without one, or make the recursion optional with `?` or `*`")
      .error("rule `Bar` is left-recursive", 13..16)
      .help("use repetition, such as `Item (',' Item)*`, or for an operator, label the alternative and add `@prec`, such as `Add: lhs:Bar '+' rhs:Bar @prec(1, left)`")
      .error("rule `Qux` can never match", 31..34)
      .help("every alternative of `Qux` needs a rule that can never match, such as `Qux` itself; add an alternative without one, or make the recursion optional with `?` or `*`")
      .error("rule `Qux` is left-recursive", 31..34)
      .help("use repetition, such as `Item (',' Item)*`, or for an operator, label the alternative and add `@prec`, such as `Add: lhs:Qux '+' rhs:Qux @prec(1, left)`")
      .run();
  }
}
