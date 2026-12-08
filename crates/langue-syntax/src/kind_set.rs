use super::*;

#[derive(Debug, Default)]
pub(crate) struct KindSet(Vec<u64>);

impl KindSet {
  pub(crate) fn contains(&self, kind: Option<SyntaxKind>) -> bool {
    let index = Self::index(kind);

    self
      .0
      .get(index / 64)
      .is_some_and(|word| word & (1 << (index % 64)) != 0)
  }

  pub(crate) fn index(kind: Option<SyntaxKind>) -> usize {
    kind.map_or(0, |kind| usize::from(kind.0) + 1)
  }
}

impl FromIterator<Option<SyntaxKind>> for KindSet {
  fn from_iter<I: IntoIterator<Item = Option<SyntaxKind>>>(iter: I) -> Self {
    let mut words = Vec::new();

    for kind in iter {
      let index = Self::index(kind);

      if words.len() <= index / 64 {
        words.resize(index / 64 + 1, 0);
      }

      words[index / 64] |= 1 << (index % 64);
    }

    Self(words)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn contains() {
    #[track_caller]
    fn case(kind: Option<SyntaxKind>, expected: bool) {
      let set = [None, Some(SyntaxKind(1)), Some(SyntaxKind(100))]
        .into_iter()
        .collect::<KindSet>();

      assert_eq!(set.contains(kind), expected);
    }

    case(None, true);
    case(Some(SyntaxKind(0)), false);
    case(Some(SyntaxKind(1)), true);
    case(Some(SyntaxKind(2)), false);
    case(Some(SyntaxKind(100)), true);
    case(Some(SyntaxKind(1000)), false);
  }
}
