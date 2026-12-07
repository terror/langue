use super::*;

#[derive(Debug, Default)]
pub(crate) struct Highlights {
  kinds: HashMap<SyntaxKind, u32>,
  legend: Vec<String>,
}

impl Highlights {
  pub(crate) fn get(&self, kind: SyntaxKind) -> Option<u32> {
    self.kinds.get(&kind).copied()
  }

  pub(crate) fn index(&self, name: &str) -> Option<u32> {
    Self::position(&self.legend, name)
  }

  pub(crate) fn legend(&self) -> &[String] {
    &self.legend
  }

  pub(crate) fn name(&self, kind: SyntaxKind) -> Option<&str> {
    self
      .get(kind)
      .map(|index| self.legend[usize::try_from(index).unwrap()].as_str())
  }

  pub(crate) fn new<'a>(
    tokens: impl IntoIterator<Item = (SyntaxKind, &'a str)>,
    names: impl IntoIterator<Item = &'a str>,
  ) -> Self {
    let tokens = tokens.into_iter().collect::<HashMap<SyntaxKind, &str>>();

    let legend = tokens
      .values()
      .copied()
      .chain(names)
      .collect::<BTreeSet<&str>>()
      .into_iter()
      .map(str::to_owned)
      .collect::<Vec<String>>();

    Self {
      kinds: tokens
        .into_iter()
        .filter_map(|(kind, name)| Some((kind, Self::position(&legend, name)?)))
        .collect(),
      legend,
    }
  }

  fn position(legend: &[String], name: &str) -> Option<u32> {
    let index = legend
      .binary_search_by(|highlight| highlight.as_str().cmp(name))
      .ok()?;

    u32::try_from(index).ok()
  }
}
