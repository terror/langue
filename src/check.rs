use super::*;

#[must_use]
pub fn check(source: &str) -> Vec<Diagnostic> {
  match Parser::parse(source) {
    Ok(grammar) => Analyzer::analyze(&Context::new(&grammar)),
    Err(diagnostics) => diagnostics,
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn examples() {
    #[track_caller]
    fn case(source: &str) {
      assert_eq!(check(source), Vec::new());
    }

    case(include_str!("../examples/graphql.langue"));
    case(include_str!("../examples/json.langue"));
    case(include_str!("../examples/just.langue"));
    case(include_str!("../examples/langue.langue"));
    case(include_str!("../examples/lua.langue"));
  }
}
