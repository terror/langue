use super::*;

#[derive(Clone, Copy, Debug, Display, EnumString, PartialEq)]
#[strum(serialize_all = "lowercase")]
pub(crate) enum Keyword {
  Kind,
  Mode,
  Token,
  Trivia,
}
