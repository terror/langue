use super::*;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct AstPtr<N> {
  node: PhantomData<fn() -> N>,
  pointer: SyntaxNodePtr,
}

impl<N: AstNode> AstPtr<N> {
  pub fn new(node: &N) -> Self {
    Self {
      node: PhantomData,
      pointer: SyntaxNodePtr::new(node.syntax()),
    }
  }

  #[must_use]
  pub fn syntax_node_ptr(&self) -> SyntaxNodePtr {
    self.pointer
  }

  #[must_use]
  pub fn to_node(&self, root: &SyntaxNode) -> Option<N> {
    self.pointer.try_to_node(root).and_then(N::cast)
  }
}
