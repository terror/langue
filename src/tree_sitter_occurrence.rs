use super::*;

#[derive(Debug)]
pub(crate) struct TreeSitterOccurrence<'src> {
  pub(crate) directive: Option<Directive<'src>>,
  pub(crate) fields: Vec<&'src str>,
  pub(crate) node: &'src str,
  pub(crate) token: &'src str,
}
