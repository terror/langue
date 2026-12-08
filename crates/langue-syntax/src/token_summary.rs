#[derive(Clone, Debug, PartialEq)]
pub struct TokenSummary {
  pub name: String,
  pub pattern: String,
  pub trivia: bool,
}
