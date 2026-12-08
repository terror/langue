use super::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Point {
  pub kind: PointKind,
  pub range: Range<usize>,
  pub rule: String,
}

impl Point {
  #[must_use]
  pub fn text(&self, source: &str) -> String {
    source[self.range.clone()]
      .split_whitespace()
      .collect::<Vec<&str>>()
      .join(" ")
  }
}
