use super::*;

pub(super) fn run(context: &Context) -> Vec<Diagnostic> {
  context
    .grammar()
    .annotations()
    .into_iter()
    .filter_map(|(_, annotation)| {
      let kind = annotation.kind()?;

      annotation
        .directive()
        .is_none()
        .then(|| Diagnostic::new(kind.usage(), annotation.name.range()))
    })
    .collect()
}
