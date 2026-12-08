use super::*;

#[derive(Debug)]
pub(crate) enum Term {
  Bind { binding: Binding, term: Box<Term> },
  Choice(Vec<Branch>),
  Eof,
  Repetition(Repetition),
  Rule(usize),
  Sequence(Vec<Term>),
  Token(SyntaxKind),
}
