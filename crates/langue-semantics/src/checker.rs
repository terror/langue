use super::*;

pub struct Checker;

impl Hooks for Checker {
  fn validate(&self, semantics: &Semantics, diagnostics: &mut Vec<Diagnostic>) {
    *diagnostics = check(&semantics.root().to_string());
  }

  fn validate_file(
    &self,
    path: &Path,
    semantics: &Semantics,
    diagnostics: &mut Vec<Diagnostic>,
  ) {
    let bundle = Bundle::new(path, semantics.root().to_string());

    *diagnostics = bundle.root(
      bundle
        .diagnostics()
        .iter()
        .cloned()
        .chain(check(bundle.text()))
        .collect(),
    );
  }
}
