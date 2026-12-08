use super::*;

pub(super) fn run(context: &Context) -> Vec<Diagnostic> {
  let grammar = context.grammar();

  let mut fields = HashSet::new();

  for rule in &grammar.rules {
    rule.walk(&mut |expression| {
      if let Expression::Field { name, .. } = expression {
        fields.insert(name.text);
      }
    });
  }

  grammar
    .annotations()
    .into_iter()
    .filter_map(|(_, annotation)| match annotation.directive()? {
      Directive::Def {
        field: Some(field), ..
      }
      | Directive::Ref {
        field: Some(field), ..
      } if !fields.contains(field.text) => Some(Diagnostic::new(
        format!("undefined field `{}`", field.text),
        field.range(),
      )),
      _ => None,
    })
    .collect()
}
