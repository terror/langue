use super::*;

pub(crate) struct EmbeddedDefinition<'a> {
  pub(crate) definition: usize,
  pub(crate) path: Vec<(&'a Embeddings, usize)>,
  pub(crate) range: Range<usize>,
  pub(crate) run: usize,
}
