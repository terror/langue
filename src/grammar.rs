use super::*;

#[derive(Debug, Default)]
pub(crate) struct Grammar<'src> {
  pub(crate) kinds: Vec<KindDeclaration<'src>>,
  pub(crate) modes: Vec<Token<'src>>,
  pub(crate) name: Option<Token<'src>>,
  pub(crate) rules: Vec<Rule<'src>>,
  pub(crate) tokens: Vec<TokenDeclaration<'src>>,
}

impl<'src> Grammar<'src> {
  pub(crate) fn annotations(
    &self,
  ) -> Vec<(AnnotationTarget, &Annotation<'src>)> {
    let mut annotations = Vec::new();

    for kind in &self.kinds {
      annotations.extend(
        kind
          .annotations
          .iter()
          .map(|annotation| (AnnotationTarget::Kind, annotation)),
      );
    }

    for token in &self.tokens {
      annotations.extend(
        token
          .annotations
          .iter()
          .map(|annotation| (AnnotationTarget::Token, annotation)),
      );
    }

    for rule in &self.rules {
      annotations.extend(
        rule
          .annotations
          .iter()
          .map(|annotation| (AnnotationTarget::Rule, annotation)),
      );

      for alternative in &rule.alternatives {
        annotations.extend(
          alternative
            .annotations
            .iter()
            .map(|annotation| (AnnotationTarget::Alternative, annotation)),
        );

        alternative.expression.walk(&mut |expression| {
          if let Expression::Annotated {
            annotations: item,
            expression,
          } = expression
          {
            let target =
              if matches!(**expression, Expression::Repetition { .. }) {
                AnnotationTarget::Repetition
              } else {
                AnnotationTarget::Item
              };

            annotations
              .extend(item.iter().map(|annotation| (target, annotation)));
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
      .filter(|annotation| annotation.kind() == Some(AnnotationKind::Entry))
  }

  pub(crate) fn entry(&self) -> Option<&Rule<'src>> {
    self
      .rules
      .iter()
      .find(|rule| rule.annotations.has(AnnotationKind::Entry))
      .or_else(|| self.rules.first())
  }
}
