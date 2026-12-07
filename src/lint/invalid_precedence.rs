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

          let fixity = match annotation.arguments.as_slice() {
            [precedence, fixity] => {
              match (precedence.as_slice(), fixity.as_slice()) {
                ([precedence], [fixity])
                  if precedence.kind == TokenKind::Number =>
                {
                  fixity.keyword().filter(|fixity| {
                    matches!(*fixity, "left" | "postfix" | "prefix" | "right")
                  })
                }
                _ => None,
              }
            }
            _ => None,
          };

          let Some(fixity) = fixity else {
            diagnostics.push(Diagnostic::new(
              "`@prec` arguments must be a precedence and `left`, `right`, `prefix` or `postfix`",
              annotation.name.range(),
            ));
            continue;
          };

          let elements = match &alternative.expression {
            Expression::Sequence(elements) => elements.as_slice(),
            expression => std::slice::from_ref(expression),
          };

          let (valid, form) = match fixity {
            "postfix" => (
              matches!(
                elements,
                [first, .., last] if recursive(first) && !recursive(last)
              ),
              format!("{} operator", rule.name.text),
            ),
            "prefix" => (
              matches!(
                elements,
                [first, .., last] if !recursive(first) && recursive(last)
              ),
              format!("operator {}", rule.name.text),
            ),
            _ => (
              matches!(
                elements,
                [first, _, .., last] if recursive(first) && recursive(last)
              ),
              format!("{0} operator {0}", rule.name.text),
            ),
          };

          if !valid {
            diagnostics.push(Diagnostic::new(
              format!("`{fixity}` operator must have the form `{form}`"),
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
      "`@prec` arguments must be a precedence and `left`, `right`, `prefix` or `postfix`",
      37..41,
    )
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
