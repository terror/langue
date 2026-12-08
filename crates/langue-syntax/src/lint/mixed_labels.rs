use super::*;

pub(super) fn run(context: &Context) -> Vec<Diagnostic> {
  let mut diagnostics = Vec::new();

  for rule in &context.grammar().rules {
    if rule.inline() || rule.labeled() || rule.labels().is_empty() {
      continue;
    }

    diagnostics.push(Diagnostic::new(
      format!(
        "rule `{}` mixes labeled and unlabeled alternatives",
        rule.name.text,
      ),
      rule.name.range(),
    ));
  }

  diagnostics
}
