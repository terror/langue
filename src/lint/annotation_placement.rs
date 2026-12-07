use super::*;

define_lint! {
  AnnotationPlacementLint {
    severity: Error,
  }
}

impl AnnotationPlacementLint {
  fn misplaced(annotation: &Annotation, target: &str) -> Option<Diagnostic> {
    matches!(
      annotation.name.text,
      "def" | "entry" | "highlight" | "prec" | "ref" | "scope"
    )
    .then(|| {
      Diagnostic::new(
        format!("`@{}` cannot be applied to {target}", annotation.name.text),
        annotation.name.range(),
      )
    })
  }

  fn run(context: &Context) -> Vec<Diagnostic> {
    let grammar = context.grammar();

    let tokens = grammar
      .tokens
      .iter()
      .map(|token| token.name.text)
      .collect::<HashSet<&str>>();

    let mut diagnostics = Vec::new();

    for token in &grammar.tokens {
      for annotation in &token.annotations {
        if annotation.name.text != "highlight" {
          diagnostics.extend(Self::misplaced(annotation, "a token"));
        }
      }
    }

    for rule in &grammar.rules {
      for annotation in &rule.annotations {
        if !matches!(annotation.name.text, "entry" | "scope") {
          diagnostics.extend(Self::misplaced(annotation, "a rule"));
        }
      }

      for alternative in &rule.alternatives {
        alternative.expression.walk(&mut |expression| {
          let Expression::Annotated {
            annotations,
            expression,
          } = expression
          else {
            return;
          };

          for annotation in annotations {
            if !matches!(annotation.name.text, "def" | "ref") {
              diagnostics.extend(Self::misplaced(annotation, "an item"));
            } else if !expression
              .reference()
              .is_some_and(|reference| tokens.contains(reference.text))
            {
              diagnostics.push(Diagnostic::new(
                format!(
                  "`@{}` can only be applied to a token",
                  annotation.name.text
                ),
                annotation.name.range(),
              ));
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
  fn item() {
    AnalyzerTest::new("grammar foo; token bar = /baz/; Qux = bar @scope;")
      .error("`@scope` cannot be applied to an item", 43..48)
      .run();
  }

  #[test]
  fn non_token_item() {
    AnalyzerTest::new("grammar foo; kind bar: hoisted; Baz = 'qux' @def(bar);")
      .error("`@def` can only be applied to a token", 45..48)
      .run();
  }

  #[test]
  fn rule() {
    AnalyzerTest::new("grammar foo; Bar @highlight(baz) = 'qux';")
      .error("`@highlight` cannot be applied to a rule", 18..27)
      .run();
  }

  #[test]
  fn token() {
    AnalyzerTest::new("grammar foo; token bar = /baz/ @scope;")
      .error("`@scope` cannot be applied to a token", 32..37)
      .run();
  }

  #[test]
  fn valid() {
    AnalyzerTest::new(
      "grammar foo; kind bar: hoisted; token bar = /baz/ @highlight(keyword); Qux @scope @entry = Quux: corge:bar @ref(bar) 'grault'? bar @def(bar, outer);",
    )
    .run();
  }
}
