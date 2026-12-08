use super::*;

#[derive(Default)]
pub struct Inlined<'src>(Vec<&'src str>);

impl<'src> Inlined<'src> {
  #[must_use]
  pub fn enter(&self, rule: &Rule<'src>) -> Option<Self> {
    if !rule.inline() || self.0.contains(&rule.name.text) {
      return None;
    }

    Some(Self(
      self.0.iter().copied().chain([rule.name.text]).collect(),
    ))
  }
}
