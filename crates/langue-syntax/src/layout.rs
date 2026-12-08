use super::*;

#[derive(
  Clone,
  Copy,
  Debug,
  Display,
  EnumString,
  Eq,
  Hash,
  Ord,
  PartialEq,
  PartialOrd,
  VariantArray,
)]
#[strum(serialize_all = "lowercase")]
pub enum Layout {
  Dedent,
  Indent,
  Newline,
}
