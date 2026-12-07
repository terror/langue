#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Fixity {
  Left,
  Postfix,
  Prefix,
  Right,
}
