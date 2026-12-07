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
      let recursive = |expression: &Expression| {
        expression
          .reference()
          .is_some_and(|reference| reference.text == rule.name.text)
      };

      for alternative in &rule.alternatives {
        for annotation in &alternative.annotations {
          if alternative.label.is_none() {
            diagnostics.push(Diagnostic::new(
              "`@prec` alternative must be labeled",
              annotation.name.range(),
            ));
          }

          let arguments = match annotation.arguments.as_slice() {
            [precedence, associativity] => matches!(
              (precedence.as_slice(), associativity.as_slice()),
              ([precedence], [associativity])
                if precedence.kind == TokenKind::Number
                  && matches!(associativity.keyword(), Some("left" | "right"))
            ),
            _ => false,
          };

          if !arguments {
            diagnostics.push(Diagnostic::new(
              "`@prec` arguments must be a precedence and `left` or `right`",
              annotation.name.range(),
            ));
          }

          let infix = match &alternative.expression {
            Expression::Sequence(elements) => matches!(
              elements.as_slice(),
              [lhs, _, rhs] if recursive(lhs) && recursive(rhs)
            ),
            _ => false,
          };

          if !infix {
            diagnostics.push(Diagnostic::new(
              format!(
                "`@prec` alternative must have the form `{0} operator {0}`",
                rule.name.text
              ),
              annotation.name.range(),
            ));
          }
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
  fn invalid_arguments() {
    AnalyzerTest::new(
      "grammar foo; Bar = Baz: Bar '+' Bar @prec(left) | 'qux';",
    )
    .error(
      "`@prec` arguments must be a precedence and `left` or `right`",
      37..41,
    )
    .run();
  }

  #[test]
  fn not_infix() {
    AnalyzerTest::new(
      "grammar foo; Bar = Baz: '+' Bar @prec(1, left) | 'qux';",
    )
    .error(
      "`@prec` alternative must have the form `Bar operator Bar`",
      33..37,
    )
    .run();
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
      "grammar foo; Bar = Baz: Bar '+' Bar @prec(1, left) | Qux: 'quux';",
    )
    .run();
  }
}
