use super::*;

#[derive(Clone, Copy, Debug, Display, EnumString, PartialEq)]
#[strum(serialize_all = "lowercase")]
pub(crate) enum AnnotationKind {
  Builtin,
  Contextual,
  Def,
  Entry,
  Highlight,
  Inline,
  Prec,
  Ref,
  Scope,
}

impl AnnotationKind {
  pub(crate) fn target(self) -> Target {
    match self {
      Self::Builtin => Target::Kind,
      Self::Def | Self::Ref => Target::Item,
      Self::Entry | Self::Inline | Self::Scope => Target::Rule,
      Self::Contextual | Self::Highlight => Target::Token,
      Self::Prec => Target::Alternative,
    }
  }

  pub(crate) fn usage(self) -> &'static str {
    match self {
      Self::Builtin => "`@builtin` expects names separated by `|`",
      Self::Contextual => "`@contextual` takes no arguments",
      Self::Def => "`@def` expects a kind and optionally `outer`",
      Self::Entry => "`@entry` takes no arguments",
      Self::Highlight => "`@highlight` expects a highlight name",
      Self::Inline => "`@inline` takes no arguments",
      Self::Prec => {
        "`@prec` expects a precedence and `left`, `right`, `prefix` or `postfix`"
      }
      Self::Ref => "`@ref` expects kinds separated by `|`",
      Self::Scope => "`@scope` takes no arguments",
    }
  }
}
