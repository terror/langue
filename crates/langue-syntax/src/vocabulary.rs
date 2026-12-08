use super::*;

#[derive(Debug)]
pub struct Vocabulary {
  pub(crate) nodes: Vec<VocabularyNode>,
  pub(crate) tokens: Vec<Vec<u8>>,
}

impl Vocabulary {
  pub(crate) fn fill(&self, node: usize, mask: &mut [bool]) {
    let mut stack = vec![node];

    while let Some(node) = stack.pop() {
      for token in &self.nodes[node].tokens {
        mask[*token] = true;
      }

      stack.extend(self.nodes[node].children.iter().map(|(_, child)| *child));
    }
  }

  #[must_use]
  pub fn is_empty(&self) -> bool {
    self.tokens.is_empty()
  }

  #[must_use]
  pub fn len(&self) -> usize {
    self.tokens.len()
  }

  pub fn new<T: AsRef<[u8]>>(tokens: impl IntoIterator<Item = T>) -> Self {
    let tokens = tokens
      .into_iter()
      .map(|token| token.as_ref().to_vec())
      .collect::<Vec<Vec<u8>>>();

    let mut nodes = vec![VocabularyNode::default()];

    for (index, token) in tokens.iter().enumerate() {
      let mut node = 0;

      for &byte in token {
        let child = nodes[node]
          .children
          .iter()
          .find(|(other, _)| *other == byte)
          .map(|(_, child)| *child);

        node = if let Some(child) = child {
          child
        } else {
          nodes.push(VocabularyNode::default());
          let child = nodes.len() - 1;
          nodes[node].children.push((byte, child));
          child
        };
      }

      if node != 0 {
        nodes[node].tokens.push(index);
      }
    }

    for node in &mut nodes {
      node.children.sort_unstable();
    }

    Self { nodes, tokens }
  }
}
