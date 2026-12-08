use super::*;

pub(super) fn run(context: &Context) -> Vec<Diagnostic> {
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
