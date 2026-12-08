use super::*;

#[derive(Clone, Copy, Debug, EnumString, PartialEq)]
#[strum(serialize_all = "lowercase")]
pub enum Placement {
  Members,
  Outer,
  Rebind,
}
