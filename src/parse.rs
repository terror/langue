use super::*;

#[derive(Debug)]
pub struct Parse {
  pub(crate) bindings: HashMap<usize, Binding>,
  pub errors: Vec<Diagnostic>,
  pub(crate) expected: BTreeSet<SyntaxKind>,
  pub green: GreenNode,
}

impl Parse {
  #[must_use]
  pub fn syntax(&self) -> SyntaxNode {
    SyntaxNode::new_root(self.green.clone())
  }
}
