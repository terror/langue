use super::*;

pub(crate) trait RangeExt {
  fn touches(&self, offset: usize) -> bool;
}

impl RangeExt for Range<usize> {
  fn touches(&self, offset: usize) -> bool {
    self.start <= offset && offset <= self.end
  }
}
