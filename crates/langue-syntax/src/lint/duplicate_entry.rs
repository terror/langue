use super::*;

pub(super) fn run(context: &Context) -> Vec<Diagnostic> {
  context
    .grammar()
    .entries()
    .skip(1)
    .map(|annotation| {
      Diagnostic::new("duplicate `@entry` annotation", annotation.name.range())
    })
    .collect()
}
