use super::*;

#[derive(Debug)]
pub(crate) struct Rule<'src> {
  pub(crate) name: Token<'src>,
  pub(crate) references: Vec<Token<'src>>,
}
