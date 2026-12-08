use super::*;

#[derive(Debug)]
pub struct Vocabulary {
  len: usize,
  pub(crate) nodes: Vec<VocabularyNode>,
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
    self.len == 0
  }

  #[must_use]
  pub fn len(&self) -> usize {
    self.len
  }

  pub fn new<T: AsRef<[u8]>>(tokens: impl IntoIterator<Item = T>) -> Self {
    let mut nodes = vec![VocabularyNode::default()];

    let mut len = 0;

    for (index, token) in tokens.into_iter().enumerate() {
      len = index + 1;

      let mut node = 0;

      for &byte in token.as_ref() {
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

    Self { len, nodes }
  }
}
