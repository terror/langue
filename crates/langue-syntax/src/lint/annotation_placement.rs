use super::*;

pub(super) fn run(context: &Context) -> Vec<Diagnostic> {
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
    rule.walk(&mut |expression| {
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
          && kind.target() == AnnotationTarget::Item
        {
          diagnostics.push(Diagnostic::new(
            format!("`@{kind}` can only be applied to a token"),
            annotation.name.range(),
          ));
        }
      }
    });
  }

  diagnostics
}
