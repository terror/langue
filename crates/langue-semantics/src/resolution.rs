use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Resolution<'a> {
  Builtin { kind: &'a str },
  Definition(Definition<'a>),
  Opaque,
  Unresolved,
}
