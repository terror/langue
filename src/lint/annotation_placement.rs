use super::*;

define_lint! {
  AnnotationPlacementLint {
    severity: Error,
  }
}

impl AnnotationPlacementLint {
  fn run(context: &Context) -> Vec<Diagnostic> {
    let grammar = context.grammar();

    let tokens = grammar
      .tokens
      .iter()
      .map(|token| token.name.text)
      .collect::<HashSet<&str>>();

    let mut diagnostics = grammar
      .annotations()
      .into_iter()
      .filter_map(|(target, annotation)| {
        let kind = annotation.kind()?;

        (kind.target() != target).then(|| {
          Diagnostic::new(
            format!("`@{kind}` cannot be applied to {target}"),
            annotation.name.range(),
          )
        })
      })
      .collect::<Vec<Diagnostic>>();

    for rule in &grammar.rules {
      for alternative in &rule.alternatives {
        alternative.expression.walk(&mut |expression| {
          let Expression::Annotated {
            annotations,
            expression,
          } = expression
          else {
            return;
          };

          if expression
            .reference()
            .is_some_and(|reference| tokens.contains(reference.text))
          {
            return;
          }

          for annotation in annotations {
            if let Some(kind) = annotation.kind()
              && kind.target() == Target::Item
            {
              diagnostics.push(Diagnostic::new(
                format!("`@{kind}` can only be applied to a token"),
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
