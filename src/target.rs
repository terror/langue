use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Target {
  Alternative,
  Item,
  Rule,
  Token,
}

impl Display for Target {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    f.write_str(match self {
      Self::Alternative => "an alternative",
      Self::Item => "an item",
      Self::Rule => "a rule",
      Self::Token => "a token",
    })
  }
}
