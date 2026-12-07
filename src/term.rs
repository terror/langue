use super::*;

#[derive(Debug)]
pub(crate) enum Term {
  Choice(Vec<Branch>),
  Eof,
  Repetition {
    enter: Prefixes,
    exit: Prefixes,
    operator: TokenKind,
    term: Box<Term>,
  },
  Rule(usize),
  Sequence(Vec<Term>),
  Token(SyntaxKind),
}
