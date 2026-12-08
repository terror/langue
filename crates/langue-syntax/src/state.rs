#[derive(Debug, PartialEq)]
pub struct State {
  pub custom: bool,
  pub example: Option<String>,
  pub message: Option<String>,
  pub rule: String,
}
