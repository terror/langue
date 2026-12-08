use super::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Fix {
  pub edits: Vec<Edit>,
  pub title: String,
}
