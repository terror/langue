use super::*;

define_lint! {
  InconsistentLabelFieldsLint {
    severity: Error,
  }
}

impl InconsistentLabelFieldsLint {
  fn run(context: &Context) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();

    for rule in &context.grammar().rules {
      let mut fields = HashMap::new();

      for alternative in &rule.alternatives {
        let Some(label) = alternative.label else {
          continue;
        };

        let expected = fields
          .entry(label.text)
          .or_insert_with(|| alternative.expression.fields());

        if *expected != alternative.expression.fields() {
          diagnostics.push(Diagnostic::new(
            format!(
              "alternatives labeled `{}` must have the same fields",
              label.text
            ),
            label.range(),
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
  fn different_fields() {
    AnalyzerTest::new(
      "grammar foo; token bar = /baz/; Qux = Quux: corge:bar | Quux: 'garply' grault:bar;",
    )
    .error("alternatives labeled `Quux` must have the same fields", 56..60)
    .run();
  }

  #[test]
  fn same_fields() {
    AnalyzerTest::new(
      "grammar foo; token bar = /baz/; Qux = Quux: corge:bar | Quux: 'grault' (corge:bar)* | Garply: 'waldo';",
    )
    .run();
  }
}
