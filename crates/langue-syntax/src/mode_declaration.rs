use super::*;

#[derive(Debug)]
pub struct ModeDeclaration<'src> {
  pub annotations: Vec<Annotation<'src>>,
  pub name: Token<'src>,
}
