#[derive(Debug, Default)]
pub(crate) struct VocabularyNode {
  pub(crate) children: Vec<(u8, usize)>,
  pub(crate) tokens: Vec<usize>,
}
