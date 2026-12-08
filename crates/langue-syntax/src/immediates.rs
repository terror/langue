use super::*;

#[derive(Debug)]
pub(crate) struct Immediates {
  bases: KindMap<SyntaxKind>,
  immediates: KindMap<SyntaxKind>,
}

impl Immediates {
  pub(crate) fn base(&self, kind: SyntaxKind) -> SyntaxKind {
    self.bases.get(kind).unwrap_or(kind)
  }

  pub(crate) fn immediate(&self, kind: SyntaxKind) -> Option<SyntaxKind> {
    self.immediates.get(kind)
  }

  pub(crate) fn is_empty(&self) -> bool {
    self.immediates.is_empty()
  }
}

impl FromIterator<(SyntaxKind, SyntaxKind)> for Immediates {
  fn from_iter<I: IntoIterator<Item = (SyntaxKind, SyntaxKind)>>(
    iter: I,
  ) -> Self {
    let pairs = iter.into_iter().collect::<Vec<(SyntaxKind, SyntaxKind)>>();

    Self {
      bases: pairs
        .iter()
        .map(|(base, immediate)| (*immediate, *base))
        .collect(),
      immediates: pairs.into_iter().collect(),
    }
  }
}
