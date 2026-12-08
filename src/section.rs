use super::*;

#[derive(Clone, Copy, Debug, Display, EnumString, Eq, PartialEq)]
#[strum(serialize_all = "lowercase")]
pub(crate) enum Section {
  Diagnostics,
  Format,
  Tree,
}
