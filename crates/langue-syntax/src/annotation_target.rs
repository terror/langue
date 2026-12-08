use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum AnnotationTarget {
  Alternative,
  Item,
  Kind,
  Repetition,
  Rule,
  Token,
}

impl Display for AnnotationTarget {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    f.write_str(match self {
      Self::Alternative => "an alternative",
      Self::Item => "an item",
      Self::Kind => "a kind",
      Self::Repetition => "a repetition",
      Self::Rule => "a rule",
      Self::Token => "a token",
    })
  }
}
