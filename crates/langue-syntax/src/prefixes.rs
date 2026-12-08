use super::*;

#[derive(Debug, Default)]
pub(crate) struct Prefixes {
  firsts: Vec<Option<SyntaxKind>>,
  pairs: Vec<(Option<SyntaxKind>, Option<SyntaxKind>)>,
  singles: Vec<Option<SyntaxKind>>,
}

impl Prefixes {
  pub(crate) fn begins(&self, first: Option<SyntaxKind>) -> bool {
    self.firsts.binary_search(&first).is_ok()
  }

  pub(crate) fn firsts(&self) -> impl Iterator<Item = Option<SyntaxKind>> {
    self.firsts.iter().copied()
  }

  pub(crate) fn matches(
    &self,
    first: Option<SyntaxKind>,
    second: Option<SyntaxKind>,
  ) -> bool {
    self.singles.binary_search(&first).is_ok()
      || self.pairs.binary_search(&(first, second)).is_ok()
  }
}

impl FromIterator<Vec<Option<SyntaxKind>>> for Prefixes {
  fn from_iter<I: IntoIterator<Item = Vec<Option<SyntaxKind>>>>(
    iter: I,
  ) -> Self {
    let mut firsts = BTreeSet::new();
    let mut pairs = BTreeSet::new();
    let mut singles = BTreeSet::new();

    for sequence in iter {
      match sequence.as_slice() {
        [first] => {
          firsts.insert(*first);
          singles.insert(*first);
        }
        [first, second] => {
          firsts.insert(*first);
          pairs.insert((*first, *second));
        }
        _ => {}
      }
    }

    Self {
      firsts: firsts.into_iter().collect(),
      pairs: pairs.into_iter().collect(),
      singles: singles.into_iter().collect(),
    }
  }
}
