use super::*;

#[derive(Clone, Copy, Debug, Display, EnumString, PartialEq)]
#[strum(serialize_all = "lowercase")]
pub enum Keyword {
  Kind,
  Mode,
  Token,
  Trivia,
}
