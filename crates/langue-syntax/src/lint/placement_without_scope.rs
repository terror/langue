use super::*;

pub(super) fn run(context: &Context) -> Vec<Diagnostic> {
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
          placement: Some((Placement::Members | Placement::Outer, placement)),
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
