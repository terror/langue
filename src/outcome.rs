use super::*;

pub(crate) struct Outcome {
  pub(crate) diagnostics: Vec<Diagnostic>,
  pub(crate) markers: Vec<Failure>,
  pub(crate) parse: Parse,
  pub(crate) unclaimed: Vec<Diagnostic>,
}
