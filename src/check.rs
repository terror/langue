use super::*;

#[must_use]
pub fn check(source: &str) -> Vec<Diagnostic> {
  Parser::parse(source)
}
