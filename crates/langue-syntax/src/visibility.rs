use super::*;

#[derive(Clone, Copy, Debug, Display, EnumString, PartialEq)]
#[strum(serialize_all = "lowercase")]
pub enum Visibility {
  Hoisted,
  Sequential,
}
