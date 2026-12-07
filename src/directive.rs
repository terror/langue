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
  Highlight {
    name: Token<'src>,
  },
  Inline,
  Prec {
    fixity: Fixity,
    precedence: u32,
  },
  Ref {
    kinds: Vec<Token<'src>>,
  },
  Scope,
}
