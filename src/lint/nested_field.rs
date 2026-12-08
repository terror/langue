use super::*;

define_lint! {
  NestedFieldLint {
    severity: Error,
  }
}

impl NestedFieldLint {
  fn run(context: &Context) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();

    for rule in &context.grammar().rules {
      rule.walk(&mut |expression| {
        if let Expression::Field { expression, .. } = expression
          && let Expression::Field { name, .. } = &**expression
        {
          diagnostics.push(Diagnostic::new(
            "an element can only have one field",
            name.range(),
          ));
        }
      });
    }

    diagnostics
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn nested() {
    AnalyzerTest::new(
      "grammar foo; token bar = /baz/; Qux = quux:(corge:bar);",
    )
    .error("an element can only have one field", 44..49)
    .run();
  }
}
