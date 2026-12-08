use super::*;

#[derive(Clone, Debug, EnumDiscriminants, PartialEq)]
#[strum_discriminants(
  name(AnnotationKind),
  derive(Display, EnumString, VariantArray),
  strum(serialize_all = "lowercase")
)]
pub enum Directive<'src> {
  Builtin {
    names: Vec<Token<'src>>,
  },
  Contextual,
  Def {
    field: Option<Token<'src>>,
    kind: Token<'src>,
    placement: Option<(Placement, Token<'src>)>,
  },
  Entry,
  Export,
  Greedy,
  Highlight {
    name: Token<'src>,
  },
  Immediate,
  Import,
  Inject {
    language: Token<'src>,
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
    field: Option<Token<'src>>,
    kinds: Vec<Token<'src>>,
    member: Option<Token<'src>>,
  },
  Scope,
  Type,
  Unused,
}

impl<'src> Directive<'src> {
  pub(crate) fn kinds(self) -> Vec<Token<'src>> {
    match self {
      Self::Def { kind, .. } => vec![kind],
      Self::Ref { kinds, .. } => kinds,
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
