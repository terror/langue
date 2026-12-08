use super::*;

#[derive(Debug)]
pub struct Alternative<'src> {
  pub(crate) annotations: Vec<Annotation<'src>>,
  pub expression: Expression<'src>,
  pub label: Option<Token<'src>>,
}

impl<'src> Alternative<'src> {
  #[must_use]
  pub fn node(&self, rule: &Rule<'src>) -> Token<'src> {
    self.label.unwrap_or(rule.name)
  }

  #[must_use]
  pub fn operator(&self) -> bool {
    !self.annotations.is_empty()
  }

  #[must_use]
  pub fn precedence(&self) -> Option<(Fixity, u32)> {
    self
      .annotations
      .directives()
      .find_map(|directive| match directive {
        Directive::Prec { fixity, precedence } => Some((fixity, precedence)),
        _ => None,
      })
  }

  pub(crate) fn range(&self) -> Range<usize> {
    let range = self.expression.range();
    self.label.map_or(range.start, |label| label.offset)..range.end
  }
}
