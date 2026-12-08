use super::*;

#[derive(Debug)]
pub(crate) struct Argument<'src> {
  pub(crate) key: Option<Token<'src>>,
  pub(crate) values: Vec<Token<'src>>,
}
