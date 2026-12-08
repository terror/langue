use super::*;

pub(crate) struct Group<'a, 'b> {
  pub(crate) inputs: Vec<&'a Input>,
  pub(crate) language: &'b Language,
}
