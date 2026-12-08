use super::*;

#[derive(Clone, Debug)]
pub(crate) struct Reference {
  pub(crate) builtin: Option<usize>,
  pub(crate) kinds: Vec<usize>,
  pub(crate) lookup: Lookup,
  pub(crate) name: String,
  pub(crate) range: Range<usize>,
  pub(crate) resolved: Option<usize>,
  pub(crate) scope: usize,
}

impl Reference {
  pub(crate) fn undefined(&self, language: &Language) -> Option<Diagnostic> {
    (self.resolved.is_none() && self.builtin.is_none()).then(|| {
      Diagnostic::new(
        format!(
          "undefined {} `{}`",
          language.kind_names(&self.kinds, " or "),
          self.name,
        ),
        self.range.clone(),
      )
    })
  }
}
