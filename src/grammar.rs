use super::*;

#[derive(Debug, Default)]
pub(crate) struct Grammar<'src> {
  pub(crate) kinds: Vec<Token<'src>>,
  pub(crate) rules: Vec<Rule<'src>>,
  pub(crate) tokens: Vec<TokenDeclaration<'src>>,
}

impl<'src> Grammar<'src> {
  pub(crate) fn annotations(&self) -> Vec<&Annotation<'src>> {
    let mut annotations = Vec::new();

    for token in &self.tokens {
      annotations.extend(&token.annotations);
    }

    for rule in &self.rules {
      annotations.extend(&rule.annotations);

      for alternative in &rule.alternatives {
        annotations.extend(&alternative.annotations);

        alternative.expression.walk(&mut |expression| {
          if let Expression::Annotated {
            annotations: expression_annotations,
            ..
          } = expression
          {
            annotations.extend(expression_annotations);
          }
        });
      }
    }

    annotations
  }

  pub(crate) fn entries(&self) -> impl Iterator<Item = &Annotation<'src>> {
    self
      .rules
      .iter()
      .flat_map(|rule| &rule.annotations)
      .filter(|annotation| annotation.name.text == "entry")
  }

  pub(crate) fn entry(&self) -> Option<&Rule<'src>> {
    self
      .rules
      .iter()
      .find(|rule| {
        rule
          .annotations
          .iter()
          .any(|annotation| annotation.name.text == "entry")
      })
      .or_else(|| self.rules.first())
  }
}
