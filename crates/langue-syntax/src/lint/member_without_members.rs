use super::*;

pub(super) fn run(context: &Context) -> Vec<Diagnostic> {
  let directives = context
    .grammar()
    .annotations()
    .into_iter()
    .filter_map(|(_, annotation)| annotation.directive())
    .collect::<Vec<Directive>>();

  let members = directives.iter().any(|directive| {
    matches!(
      directive,
      Directive::Def {
        placement: Some((Placement::Members, _)),
        ..
      }
    )
  });

  if members {
    return Vec::new();
  }

  directives
    .into_iter()
    .filter_map(|directive| match directive {
      Directive::Ref {
        member: Some(member),
        ..
      } => Some(Diagnostic::new(
        "`member` reference cannot resolve without a `@def` with `members`",
        member.range(),
      )),
      _ => None,
    })
    .collect()
}
