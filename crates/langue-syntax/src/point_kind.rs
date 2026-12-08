use super::*;

#[derive(Clone, Copy, Debug, Display, Eq, IntoStaticStr, PartialEq)]
#[strum(serialize_all = "snake_case")]
pub enum PointKind {
  Alternative,
  Choice,
  Operator,
  Optional,
  Repetition,
  Rule,
}
