use super::*;

#[derive(Default)]
pub(crate) struct Accessors<'src>(BTreeMap<&'src str, Option<Accessor<'src>>>);

impl<'src> Accessors<'src> {
  pub(crate) fn insert(
    &mut self,
    key: &'src str,
    accessor: Option<Accessor<'src>>,
    combine: fn(Accessor<'src>, &Accessor<'src>) -> Option<Accessor<'src>>,
  ) {
    self
      .0
      .entry(key)
      .and_modify(|existing| {
        *existing = existing
          .take()
          .zip(accessor.as_ref())
          .and_then(|(existing, accessor)| combine(existing, accessor));
      })
      .or_insert(accessor);
  }

  pub(crate) fn into_accessors(self) -> impl Iterator<Item = Accessor<'src>> {
    self.0.into_values().flatten()
  }

  pub(crate) fn merge(&mut self, other: Self) {
    for (key, accessor) in other.0 {
      self.insert(key, accessor, Accessor::merge);
    }
  }
}
