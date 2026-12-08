use super::*;

pub(crate) struct GreenTokens<'a> {
  offset: usize,
  stack: Vec<Children<'a>>,
}

impl<'a> GreenTokens<'a> {
  pub(crate) fn new(root: &'a GreenNodeData) -> Self {
    Self {
      offset: 0,
      stack: vec![root.children()],
    }
  }
}

impl<'a> Iterator for GreenTokens<'a> {
  type Item = (SyntaxKind, &'a str, usize);

  fn next(&mut self) -> Option<Self::Item> {
    loop {
      match self.stack.last_mut()?.next() {
        None => {
          self.stack.pop();
        }
        Some(NodeOrToken::Node(node)) => self.stack.push(node.children()),
        Some(NodeOrToken::Token(token)) => {
          let start = self.offset;

          self.offset += usize::from(token.text_len());

          return Some((SyntaxKind(token.kind().0), token.text(), start));
        }
      }
    }
  }
}
