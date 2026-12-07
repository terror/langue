use super::*;

#[derive(Clone, Copy, Debug, Display, EnumString, PartialEq)]
#[strum(serialize_all = "lowercase")]
pub(crate) enum AnnotationKind {
  Def,
  Entry,
  Highlight,
  Prec,
  Ref,
  Scope,
}

impl AnnotationKind {
  pub(crate) fn target(self) -> Target {
    match self {
      Self::Def | Self::Ref => Target::Item,
      Self::Entry | Self::Scope => Target::Rule,
      Self::Highlight => Target::Token,
      Self::Prec => Target::Alternative,
    }
  }
}
