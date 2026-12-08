use super::*;

#[derive(Clone, Copy, Debug, EnumString, PartialEq)]
#[strum(serialize_all = "lowercase")]
pub(crate) enum Placement {
  Members,
  Outer,
}
