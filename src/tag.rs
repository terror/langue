#[cfg(feature = "server")]
use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Tag {
  Deprecated,
  Unnecessary,
}

#[cfg(feature = "server")]
impl From<Tag> for lsp_types::DiagnosticTag {
  fn from(tag: Tag) -> Self {
    match tag {
      Tag::Deprecated => Self::DEPRECATED,
      Tag::Unnecessary => Self::UNNECESSARY,
    }
  }
}
