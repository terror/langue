use super::*;

#[derive(Clone, Debug)]
pub struct Scope {
  pub(crate) definitions: FxHashMap<String, Vec<usize>>,
  pub parent: Option<usize>,
  pub range: Range<usize>,
}

impl Scope {
  pub(crate) fn contains(&self, offset: usize) -> bool {
    self.range.start < offset && offset < self.range.end
  }
}
