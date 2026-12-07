use super::*;

#[must_use]
pub fn check(source: &str) -> Vec<Diagnostic> {
  match Parser::parse(source) {
    Ok(grammar) => Analyzer::analyze(&grammar),
    Err(diagnostics) => diagnostics,
  }
}
