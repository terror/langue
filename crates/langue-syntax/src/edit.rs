use super::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Edit {
  pub range: Range<usize>,
  pub text: String,
}

impl Edit {
  pub fn apply(&self, text: &mut String) {
    text.replace_range(self.range.clone(), &self.text);
  }
}
