use super::*;

#[derive(Debug)]
pub struct LayoutDeclaration<'src> {
  pub layout: Layout,
  pub name: Token<'src>,
}
