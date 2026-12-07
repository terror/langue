use super::*;

define_lint! {
  EmptyTokenLint {
    severity: Warning,
  }
}

impl EmptyTokenLint {
  fn run(context: &Context) -> Vec<Diagnostic> {
    context
      .grammar()
      .tokens
      .iter()
      .filter(|token| {
        regex_syntax::parse(token.regex.contents())
          .is_ok_and(|hir| hir.properties().minimum_len() == Some(0))
      })
      .map(|token| {
        Diagnostic::new("regex can match empty input", token.regex.range())
      })
      .collect()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn empty() {
    AnalyzerTest::new("grammar foo; token bar = /[a-z]*/; Baz = bar;")
      .warning("regex can match empty input", 25..33)
      .run();
  }
}
