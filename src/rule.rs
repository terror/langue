use super::*;

#[derive(Debug)]
pub(crate) struct Rule<'src> {
  pub(crate) body: Expression<'src>,
  pub(crate) name: Token<'src>,
}
