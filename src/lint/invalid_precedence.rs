use super::*;

define_lint! {
  InvalidPrecedenceLint {
    severity: Error,
  }
}

impl InvalidPrecedenceLint {
  fn run(context: &Context) -> Vec<Diagnostic> {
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
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn duplicate() {
    AnalyzerTest::new(
      "grammar foo; Bar = Baz: Bar '+' Bar @prec(1, left) @prec(2, right) | 'qux';",
    )
    .error("duplicate `@prec` annotation", 52..56)
    .run();
  }

  #[test]
  fn invalid_form() {
    #[track_caller]
    fn case(alternative: &str, message: &str) {
      let text = format!("grammar foo; Bar = {alternative} | 'qux';");
      let start = text.find("prec").unwrap();
      AnalyzerTest::new(&text)
        .error(message, start..start + 4)
        .run();
    }

    case(
      "Baz: '+' Bar @prec(1, left)",
      "`left` operator must have the form `Bar operator Bar`",
    );
    case(
      "Baz: Bar '!' @prec(1, prefix)",
      "`prefix` operator must have the form `operator Bar`",
    );
    case(
      "Baz: '-' Bar @prec(1, postfix)",
      "`postfix` operator must have the form `Bar operator`",
    );
  }

  #[test]
  fn unlabeled() {
    AnalyzerTest::new("grammar foo; Bar = Bar '+' Bar @prec(1, left) | 'baz';")
      .error("`@prec` alternative must be labeled", 32..36)
      .run();
  }

  #[test]
  fn valid() {
    AnalyzerTest::new(
      "grammar foo; Bar = Baz: Bar '+' Bar @prec(1, left) | Qux: '-' Bar @prec(2, prefix) | Quux: Bar '!' @prec(3, postfix) | Corge: 'grault';",
    )
    .run();
  }
}
