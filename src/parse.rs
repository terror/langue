use super::*;

#[derive(Debug)]
pub struct Parse {
  pub errors: Vec<Diagnostic>,
  pub green: GreenNode,
}

impl Parse {
  #[must_use]
  pub fn syntax(&self) -> SyntaxNode {
    SyntaxNode::new_root(self.green.clone())
  }
}
