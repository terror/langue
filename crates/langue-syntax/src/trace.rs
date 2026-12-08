pub(crate) trait Trace {
  fn hit(&mut self, point: usize);
}

impl Trace for () {
  fn hit(&mut self, _: usize) {}
}

impl Trace for Vec<bool> {
  fn hit(&mut self, point: usize) {
    if let Some(hit) = self.get_mut(point) {
      *hit = true;
    }
  }
}
