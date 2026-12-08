use super::*;

#[derive(Debug, Default)]
pub struct Highlights {
  kinds: HashMap<SyntaxKind, u32>,
  legend: Vec<String>,
}

impl Highlights {
  #[must_use]
  pub fn get(&self, kind: SyntaxKind) -> Option<u32> {
    self.kinds.get(&kind).copied()
  }

  #[must_use]
  pub fn index(&self, name: &str) -> Option<u32> {
    Self::position(&self.legend, name)
  }

  #[must_use]
  pub fn legend(&self) -> &[String] {
    &self.legend
  }

  #[must_use]
  pub fn name(&self, kind: SyntaxKind) -> Option<&str> {
    self
      .get(kind)
      .and_then(|index| self.legend.get(usize::try_from(index).ok()?))
      .map(String::as_str)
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
