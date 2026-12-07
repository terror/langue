use super::*;

#[derive(Debug)]
pub(crate) enum Expr {
  Choice(Vec<Branch>),
  Repetition {
    enter: Prefixes,
    exit: Prefixes,
    expression: Box<Expr>,
    operator: TokenKind,
  },
  Rule(usize),
  Sequence(Vec<Expr>),
  Token(SyntaxKind),
}
