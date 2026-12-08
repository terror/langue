use super::*;

#[derive(Debug)]
pub(crate) enum Term {
  Bind {
    binding: Binding,
    term: Box<Term>,
  },
  Choice {
    branches: Vec<Branch>,
    dispatch: Dispatch,
    site: usize,
  },
  Eof {
    site: usize,
  },
  Repetition(Repetition),
  Rule(usize),
  Sequence(Vec<Term>),
  Token {
    kind: SyntaxKind,
    site: usize,
  },
  Type(Box<Term>),
}
