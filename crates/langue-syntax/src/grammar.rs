use super::*;

#[derive(Debug)]
pub struct Grammar<'src> {
  pub(crate) header: Range<usize>,
  pub(crate) imports: Vec<ImportDeclaration<'src>>,
  pub indent: Option<Token<'src>>,
  pub(crate) kinds: Vec<KindDeclaration<'src>>,
  pub(crate) languages: Vec<LanguageDeclaration<'src>>,
  pub layouts: Vec<LayoutDeclaration<'src>>,
  pub modes: Vec<ModeDeclaration<'src>>,
  pub name: Token<'src>,
  pub rules: Vec<Rule<'src>>,
  pub tokens: Vec<TokenDeclaration<'src>>,
}

impl<'src> Grammar<'src> {
  #[must_use]
  pub fn annotation(&self, kind: AnnotationKind) -> Option<&Annotation<'src>> {
    self
      .annotations()
      .into_iter()
      .map(|(_, annotation)| annotation)
      .find(|annotation| annotation.kind() == Some(kind))
  }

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

    for mode in &self.modes {
      annotations.extend(
        mode
          .annotations
          .iter()
          .map(|annotation| (AnnotationTarget::Mode, annotation)),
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

  #[must_use]
  pub fn entry(&self) -> Option<&Rule<'src>> {
    self
      .rules
      .iter()
      .find(|rule| rule.annotations.has(AnnotationKind::Entry))
      .or_else(|| self.rules.first())
  }
}
