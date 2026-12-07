use super::*;

#[derive(Debug)]
pub(crate) struct Prefixes(pub(crate) Vec<Vec<Option<SyntaxKind>>>);

impl Prefixes {
  pub(crate) fn begins(&self, first: Option<SyntaxKind>) -> bool {
    self
      .0
      .iter()
      .any(|sequence| sequence.first() == Some(&first))
  }

  pub(crate) fn firsts(&self) -> BTreeSet<Option<SyntaxKind>> {
    self
      .0
      .iter()
      .filter_map(|sequence| sequence.first().copied())
      .collect()
  }

  pub(crate) fn matches(
    &self,
    first: Option<SyntaxKind>,
    second: Option<SyntaxKind>,
  ) -> bool {
    self.0.iter().any(|sequence| match sequence.as_slice() {
      [kind] => *kind == first,
      [kind, next] => *kind == first && *next == second,
      _ => false,
    })
  }
}
