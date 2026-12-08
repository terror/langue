use super::*;

#[derive(Clone, Debug)]
pub(crate) struct Scope {
  pub(crate) definitions: HashMap<String, Vec<usize>>,
  pub(crate) parent: Option<usize>,
  pub(crate) range: Range<usize>,
}

impl Scope {
  pub(crate) fn contains(&self, offset: usize) -> bool {
    self.range.start < offset && offset < self.range.end
  }
}
