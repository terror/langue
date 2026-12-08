use super::*;

#[derive(Clone, Copy, Debug, Display, EnumString, PartialEq, VariantArray)]
#[strum(serialize_all = "lowercase")]
pub(crate) enum AnnotationKind {
  Builtin,
  Contextual,
  Def,
  Entry,
  Export,
  Greedy,
  Highlight,
  Import,
  Inline,
  Mode,
  Pop,
  Prec,
  Push,
  Ref,
  Scope,
  Unused,
}

impl AnnotationKind {
  pub(crate) fn target(self) -> AnnotationTarget {
    match self {
      Self::Builtin | Self::Export | Self::Unused => AnnotationTarget::Kind,
      Self::Def | Self::Import | Self::Ref => AnnotationTarget::Item,
      Self::Entry | Self::Inline | Self::Scope => AnnotationTarget::Rule,
      Self::Greedy => AnnotationTarget::Repetition,
      Self::Contextual
      | Self::Highlight
      | Self::Mode
      | Self::Pop
      | Self::Push => AnnotationTarget::Token,
      Self::Prec => AnnotationTarget::Alternative,
    }
  }

  pub(crate) fn usage(self) -> &'static str {
    match self {
      Self::Builtin => "`@builtin` expects names separated by `|`",
      Self::Contextual => "`@contextual` takes no arguments",
      Self::Def => "`@def` expects a kind and optionally `outer` or `members`",
      Self::Entry => "`@entry` takes no arguments",
      Self::Export => "`@export` takes no arguments",
      Self::Greedy => "`@greedy` takes no arguments",
      Self::Highlight => "`@highlight` expects a highlight name",
      Self::Import => "`@import` takes no arguments",
      Self::Inline => "`@inline` takes no arguments",
      Self::Mode => "`@mode` expects modes separated by `|`",
      Self::Pop => "`@pop` takes no arguments",
      Self::Prec => {
        "`@prec` expects a precedence and `left`, `right`, `prefix` or `postfix`"
      }
      Self::Push => "`@push` expects a mode",
      Self::Ref => {
        "`@ref` expects kinds separated by `|` and optionally `member`"
      }
      Self::Scope => "`@scope` takes no arguments",
      Self::Unused => "`@unused` takes no arguments",
    }
  }
}
