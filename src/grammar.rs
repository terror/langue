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
}
