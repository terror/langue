use super::*;

#[derive(Debug)]
pub(crate) enum Pattern {
  Literal(String),
  Regex(Regex),
}

impl Pattern {
  pub(crate) fn match_length(&self, text: &str) -> Option<usize> {
    match self {
      Self::Literal(literal) => {
        text.starts_with(literal).then_some(literal.len())
      }
      Self::Regex(regex) => regex.find(text).map(|found| found.end()),
    }
  }
}
