use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Directive<'src> {
  Builtin {
    names: Vec<Token<'src>>,
  },
  Contextual,
  Def {
    kind: Token<'src>,
    outer: Option<Token<'src>>,
  },
  Entry,
  Export,
  Greedy,
  Highlight {
    name: Token<'src>,
  },
  Import,
  Inline,
  Mode {
    modes: Vec<Token<'src>>,
  },
  Pop,
  Prec {
    fixity: Fixity,
    precedence: u32,
  },
  Push {
    mode: Token<'src>,
  },
  Ref {
    kinds: Vec<Token<'src>>,
  },
  Scope,
  Unused,
}

impl<'src> Directive<'src> {
  pub(crate) fn kinds(self) -> Vec<Token<'src>> {
    match self {
      Self::Def { kind, .. } => vec![kind],
      Self::Ref { kinds } => kinds,
      _ => Vec::new(),
    }
  }

  pub(crate) fn modes(self) -> Vec<Token<'src>> {
    match self {
      Self::Mode { modes } => modes,
      Self::Push { mode } => vec![mode],
      _ => Vec::new(),
    }
  }
}
