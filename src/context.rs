use super::*;

pub(crate) struct Context<'a> {
  pub(crate) external: &'a dyn Fn(&Reference) -> Option<Target>,
  pub(crate) file: usize,
  pub(crate) sources: &'a [(&'a str, &'a str)],
}
