use super::*;

#[derive(Debug, Default)]
pub(crate) struct Prefixes {
  begins: KindSet,
  firsts: Vec<Option<SyntaxKind>>,
  pairs: Vec<(Option<SyntaxKind>, Option<SyntaxKind>)>,
  singles: KindSet,
}

impl Prefixes {
  pub(crate) fn begins(&self, first: Option<SyntaxKind>) -> bool {
    self.begins.contains(first)
  }

  pub(crate) fn firsts(
    &self,
  ) -> impl Iterator<Item = Option<SyntaxKind>> + Clone {
    self.firsts.iter().copied()
  }

  pub(crate) fn matches(
    &self,
    first: Option<SyntaxKind>,
    second: Option<SyntaxKind>,
  ) -> bool {
    self.singles.contains(first)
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
      begins: firsts.iter().copied().collect(),
      firsts: firsts.into_iter().collect(),
      pairs: pairs.into_iter().collect(),
      singles: singles.into_iter().collect(),
    }
  }
}
