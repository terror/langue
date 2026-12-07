use super::*;

#[derive(Debug, Default)]
pub(crate) struct Grammar<'src> {
  pub(crate) kinds: Vec<Token<'src>>,
  pub(crate) references: Vec<Token<'src>>,
  pub(crate) rules: Vec<Token<'src>>,
  pub(crate) tokens: Vec<Token<'src>>,
}
