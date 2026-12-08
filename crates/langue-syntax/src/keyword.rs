use super::*;

#[derive(Clone, Copy, Debug, Display, EnumString, PartialEq)]
#[strum(serialize_all = "lowercase")]
pub(crate) enum Keyword {
  Import,
  Indent,
  Kind,
  Layout,
  Mode,
  Token,
  Trivia,
}
