use super::*;

define_lint! {
  OuterWithoutScopeLint {
    severity: Error,
  }
}

impl OuterWithoutScopeLint {
  fn run(context: &Context) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();

    for rule in &context.grammar().rules {
      if rule
        .annotations
        .iter()
        .any(|annotation| annotation.kind() == Some(AnnotationKind::Scope))
      {
        continue;
      }

      for alternative in &rule.alternatives {
        alternative.expression.walk(&mut |expression| {
          let Expression::Annotated { annotations, .. } = expression else {
            return;
          };

          for annotation in annotations {
            if annotation.kind() != Some(AnnotationKind::Def) {
              continue;
            }

            for outer in annotation.arguments.iter().skip(1).flatten() {
              if outer.keyword() == Some("outer") {
                diagnostics.push(Diagnostic::new(
                  "`outer` can only be used in a `@scope` rule",
                  outer.range(),
                ));
              }
            }
          }
        });
      }
    }

    diagnostics
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn scope() {
    AnalyzerTest::new(
      "grammar foo; kind bar: hoisted; token baz = /qux/; Quux @scope = baz @def(bar, outer);",
    )
    .run();
  }

  #[test]
  fn without_scope() {
    AnalyzerTest::new(
      "grammar foo; kind bar: hoisted; token baz = /qux/; Quux = baz @def(bar, outer);",
    )
    .error("`outer` can only be used in a `@scope` rule", 72..77)
    .run();
  }
}
