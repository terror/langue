use super::*;

pub(crate) struct Warning;

impl Hooks for Warning {
  fn validate(
    &self,
    _semantics: &Semantics,
    diagnostics: &mut Vec<Diagnostic>,
  ) {
    diagnostics.push(Diagnostic::warning("bar", 0..1));
  }
}
