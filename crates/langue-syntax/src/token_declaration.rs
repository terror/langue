use super::*;

#[derive(Debug)]
pub struct TokenDeclaration<'src> {
  pub annotations: Vec<Annotation<'src>>,
  pub name: Token<'src>,
  pub regex: Token<'src>,
  pub trivia: bool,
}
