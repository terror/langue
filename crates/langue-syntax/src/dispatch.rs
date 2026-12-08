use super::*;

#[derive(Debug, Default)]
pub(crate) struct Dispatch {
  indices: Vec<usize>,
  offsets: Vec<usize>,
}

impl Dispatch {
  pub(crate) fn get(&self, first: Option<SyntaxKind>) -> &[usize] {
    let slot = KindSet::index(first);

    match (self.offsets.get(slot), self.offsets.get(slot + 1)) {
      (Some(start), Some(end)) => &self.indices[*start..*end],
      _ => &[],
    }
  }
}

impl<'a> FromIterator<&'a Prefixes> for Dispatch {
  fn from_iter<I: IntoIterator<Item = &'a Prefixes>>(iter: I) -> Self {
    let mut buckets = Vec::<Vec<usize>>::new();

    for (index, prefixes) in iter.into_iter().enumerate() {
      for first in prefixes.firsts() {
        let slot = KindSet::index(first);

        if buckets.len() <= slot {
          buckets.resize_with(slot + 1, Vec::new);
        }

        buckets[slot].push(index);
      }
    }

    let mut indices = Vec::new();
    let mut offsets = vec![0];

    for bucket in buckets {
      indices.extend(bucket);
      offsets.push(indices.len());
    }

    Self { indices, offsets }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn get() {
    #[track_caller]
    fn case(first: Option<SyntaxKind>, expected: &[usize]) {
      let prefixes = [
        vec![vec![Some(SyntaxKind(3))]],
        vec![vec![None], vec![Some(SyntaxKind(5))]],
        vec![vec![Some(SyntaxKind(3)), Some(SyntaxKind(4))]],
      ]
      .into_iter()
      .map(|sequences| sequences.into_iter().collect::<Prefixes>())
      .collect::<Vec<Prefixes>>();

      assert_eq!(prefixes.iter().collect::<Dispatch>().get(first), expected);
    }

    case(None, &[1]);
    case(Some(SyntaxKind(3)), &[0, 2]);
    case(Some(SyntaxKind(4)), &[]);
    case(Some(SyntaxKind(5)), &[1]);
    case(Some(SyntaxKind(100)), &[]);
  }
}
