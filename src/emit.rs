use super::*;

pub(crate) trait Emit {
  fn emit(
    context: &Context<'_, '_>,
    language: &Language,
  ) -> Result<Vec<Artifact>, Vec<Diagnostic>>;
}
