use super::*;

pub(super) fn run(context: &Context) -> Vec<Diagnostic> {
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
