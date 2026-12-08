use super::*;

pub(super) fn run(context: &Context) -> Vec<Diagnostic> {
  let mut diagnostics = Vec::new();

  for rule in &context.grammar().rules {
    for alternative in &rule.alternatives {
      for annotation in &alternative.annotations {
        if alternative.label.is_none() {
          diagnostics.push(Diagnostic::new(
            "`@prec` alternative must be labeled",
            annotation.name.range(),
          ));
        }

        if let Some(Directive::Prec { fixity, .. }) = annotation.directive()
          && fixity
            .operator(alternative.expression.elements(), rule.name.text)
            .is_none()
        {
          diagnostics.push(Diagnostic::new(
            format!(
              "`{fixity}` operator must have the form `{}`",
              fixity.form(rule.name.text)
            ),
            annotation.name.range(),
          ));
        }
      }

      for annotation in alternative
        .annotations
        .iter()
        .filter(|annotation| annotation.kind() == Some(AnnotationKind::Prec))
        .skip(1)
      {
        diagnostics.push(Diagnostic::new(
          "duplicate `@prec` annotation",
          annotation.name.range(),
        ));
      }
    }
  }

  diagnostics
}
