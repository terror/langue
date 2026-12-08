use super::*;

#[derive(Clone, Copy, Debug, Display, PartialEq)]
#[strum(serialize_all = "lowercase")]
pub enum Bump {
  Major,
  Minor,
  Patch,
}
