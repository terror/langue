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

  pub(crate) fn legend(&self) -> &[String] {
    &self.legend
  }
}

impl<'a> FromIterator<(SyntaxKind, &'a str)> for Highlights {
  fn from_iter<I: IntoIterator<Item = (SyntaxKind, &'a str)>>(iter: I) -> Self {
    let highlights = iter.into_iter().collect::<HashMap<SyntaxKind, &str>>();

    let legend = highlights
      .values()
      .copied()
      .collect::<BTreeSet<&str>>()
      .into_iter()
      .collect::<Vec<&str>>();

    Self {
      kinds: highlights
        .into_iter()
        .map(|(kind, highlight)| {
          let index = legend.partition_point(|name| *name < highlight);
          (kind, u32::try_from(index).unwrap_or(u32::MAX))
        })
        .collect(),
      legend: legend.into_iter().map(str::to_owned).collect(),
    }
  }
}
