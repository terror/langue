#[derive(Clone, Debug, PartialEq)]
pub struct Merge {
  pub conflicts: usize,
  pub text: String,
}
