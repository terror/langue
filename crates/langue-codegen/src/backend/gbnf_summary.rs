use super::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct GbnfSummary {
  pub(crate) first: u64,
  pub(crate) last: BTreeSet<u64>,
  pub(crate) nullable: bool,
}

impl GbnfSummary {
  pub(crate) fn blocks(&self, context: u64) -> Vec<u64> {
    let mut blocks = BTreeMap::<Vec<bool>, u64>::new();

    for atom in 0..u64::BITS {
      let bit = 1 << atom;

      if context & bit == 0 {
        continue;
      }

      let signature = self
        .last
        .iter()
        .map(|conflicts| conflicts & bit != 0)
        .collect::<Vec<bool>>();

      *blocks.entry(signature).or_default() |= bit;
    }

    blocks.into_values().collect()
  }

  pub(crate) fn class(&self) -> Option<u64> {
    if self.nullable || self.last.len() != 1 {
      return None;
    }

    self.last.first().copied()
  }

  pub(crate) fn conflicts(&self) -> u64 {
    self.last.iter().fold(0, |conflicts, last| conflicts | last)
  }
}
