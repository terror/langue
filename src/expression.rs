use super::*;

#[derive(Debug)]
pub(crate) enum Expression<'src> {
  Atom(Token<'src>),
  Choice(Vec<Expression<'src>>),
  Repetition {
    expression: Box<Expression<'src>>,
    operator: Token<'src>,
  },
  Sequence(Vec<Expression<'src>>),
}

impl<'src> Expression<'src> {
  pub(crate) fn nullable(&self, rules: &HashSet<&str>) -> bool {
    match self {
      Self::Atom(token) => {
        token.kind == TokenKind::Ident && rules.contains(token.text)
      }
      Self::Choice(expressions) => expressions
        .iter()
        .any(|expression| expression.nullable(rules)),
      Self::Repetition {
        expression,
        operator,
      } => operator.kind != TokenKind::Plus || expression.nullable(rules),
      Self::Sequence(expressions) => expressions
        .iter()
        .all(|expression| expression.nullable(rules)),
    }
  }

  pub(crate) fn references(&self) -> Vec<Token<'src>> {
    match self {
      Self::Atom(token) => {
        if token.kind == TokenKind::Ident {
          vec![*token]
        } else {
          Vec::new()
        }
      }
      Self::Choice(expressions) | Self::Sequence(expressions) => {
        expressions.iter().flat_map(Self::references).collect()
      }
      Self::Repetition { expression, .. } => expression.references(),
    }
  }
}
