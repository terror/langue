use super::*;

#[derive(Debug)]
pub struct Rule<'src> {
  pub alternatives: Vec<Alternative<'src>>,
  pub(crate) annotations: Vec<Annotation<'src>>,
  pub name: Token<'src>,
}

impl<'src> Rule<'src> {
  #[must_use]
  pub fn hidden(&self) -> bool {
    self.inline() || self.labeled()
  }

  #[must_use]
  pub fn inline(&self) -> bool {
    self.annotations.has(AnnotationKind::Inline)
  }

  #[must_use]
  pub fn labeled(&self) -> bool {
    self
      .alternatives
      .iter()
      .all(|alternative| alternative.label.is_some())
  }

  #[must_use]
  pub fn labels(&self) -> Vec<&'src str> {
    let mut labels = Vec::new();

    for alternative in &self.alternatives {
      if let Some(label) = alternative.label
        && !labels.contains(&label.text)
      {
        labels.push(label.text);
      }
    }

    labels
  }

  pub(crate) fn nodes(&self) -> impl Iterator<Item = Token<'src>> {
    iter::once(self.name).chain(
      self
        .alternatives
        .iter()
        .filter_map(|alternative| alternative.label),
    )
  }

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

  pub(crate) fn walk<'a>(&'a self, f: &mut impl FnMut(&'a Expression<'src>)) {
    for alternative in &self.alternatives {
      alternative.expression.walk(f);
    }
  }
}
