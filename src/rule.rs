use super::*;

#[derive(Debug)]
pub(crate) struct Rule<'src> {
  pub(crate) alternatives: Vec<Alternative<'src>>,
  pub(crate) annotations: Vec<Annotation<'src>>,
  pub(crate) name: Token<'src>,
}

impl<'src> Rule<'src> {
  pub(crate) fn nullable(&self, rules: &HashSet<&str>) -> bool {
    self
      .alternatives
      .iter()
      .any(|alternative| alternative.expression.nullable(rules))
  }

  pub(crate) fn references(&self) -> Vec<Token<'src>> {
    self
      .alternatives
      .iter()
      .flat_map(|alternative| alternative.expression.references())
      .collect()
  }
}
