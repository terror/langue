use super::*;

#[derive(Debug)]
pub struct Parse {
  pub errors: Vec<Diagnostic>,
  pub green: GreenNode,
}
