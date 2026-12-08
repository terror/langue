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

      (!kind.applies(target)).then(|| {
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

      let token = expression
        .reference()
        .is_some_and(|reference| tokens.contains(reference.text));

      let literal = matches!(**expression, Expression::Literal(_));

      for annotation in annotations {
        let Some(kind) = annotation.kind() else {
          continue;
        };

        if !kind.binds_token() && kind != AnnotationKind::Immediate {
          continue;
        }

        if diagnostics
          .iter()
          .any(|diagnostic| diagnostic.range == annotation.name.range())
        {
          continue;
        }

        let message = match kind {
          AnnotationKind::Immediate if token || literal => continue,
          AnnotationKind::Immediate => {
            format!("`@{kind}` can only be applied to a token or literal")
          }
          _ if token => continue,
          _ => format!("`@{kind}` can only be applied to a token"),
        };

        diagnostics.push(Diagnostic::new(message, annotation.name.range()));
      }
    });
  }

  diagnostics
}
