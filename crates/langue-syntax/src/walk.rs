use super::*;

pub(crate) struct Walk<'a> {
  pub(crate) mask: Vec<bool>,
  pub(crate) stream: Vec<u8>,
  pub(crate) vocabulary: &'a Vocabulary,
}
