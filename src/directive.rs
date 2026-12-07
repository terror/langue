use super::*;

#[derive(Debug, PartialEq)]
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
  Greedy,
  Highlight {
    name: Token<'src>,
  },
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
}
