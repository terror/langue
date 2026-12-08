use super::*;

pub trait AstNode: Sized {
  fn cast(node: SyntaxNode) -> Option<Self>;

  fn syntax(&self) -> &SyntaxNode;
}
