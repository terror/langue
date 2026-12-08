use super::*;

define_lint! {
  PlacementWithoutScopeLint {
    severity: Error,
  }
}

impl PlacementWithoutScopeLint {
  fn run(context: &Context) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();

    for rule in &context.grammar().rules {
      if rule.annotations.has(AnnotationKind::Scope) {
        continue;
      }

      rule.walk(&mut |expression| {
        let Expression::Annotated { annotations, .. } = expression else {
          return;
        };

        for directive in annotations.directives() {
          if let Directive::Def {
            placement: Some((_, placement)),
            ..
          } = directive
          {
            diagnostics.push(Diagnostic::new(
              format!(
                "`{}` can only be used in a `@scope` rule",
                placement.text,
              ),
              placement.range(),
            ));
          }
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
  fn scope() {
    AnalyzerTest::new(
      "grammar foo; kind bar: hoisted; token baz = /qux/; Quux @scope = baz @def(bar, outer);",
    )
    .run();
  }

  #[test]
  fn without_scope() {
    #[track_caller]
    fn case(placement: &str) {
      AnalyzerTest::new(&format!(
        "grammar foo; kind bar: hoisted; token baz = /qux/; Quux = baz @def(bar, {placement});",
      ))
      .error(
        &format!("`{placement}` can only be used in a `@scope` rule"),
        72..72 + placement.len(),
      )
      .run();
    }

    case("outer");
    case("members");
  }
}
