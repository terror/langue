use super::*;

#[derive(Debug, Default)]
pub(crate) struct KindMap<T>(Vec<Option<T>>);

impl<T> KindMap<T> {
  pub(crate) fn contains(&self, kind: SyntaxKind) -> bool {
    self.0.get(usize::from(kind.0)).is_some_and(Option::is_some)
  }

  pub(crate) fn is_empty(&self) -> bool {
    self.0.is_empty()
  }
}

impl<T: Copy> KindMap<T> {
  pub(crate) fn get(&self, kind: SyntaxKind) -> Option<T> {
    self.0.get(usize::from(kind.0)).copied().flatten()
  }
}

impl<T> FromIterator<(SyntaxKind, T)> for KindMap<T> {
  fn from_iter<I: IntoIterator<Item = (SyntaxKind, T)>>(iter: I) -> Self {
    let mut values = Vec::new();

    for (kind, value) in iter {
      let index = usize::from(kind.0);

      if values.len() <= index {
        values.resize_with(index + 1, || None);
      }

      values[index] = Some(value);
    }

    Self(values)
  }
}
