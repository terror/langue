use super::*;

define_lint! {
  ReservedNameLint {
    severity: Error,
  }
}

impl ReservedNameLint {
  fn run(context: &Context) -> Vec<Diagnostic> {
    context
      .symbols()
      .iter()
      .filter(|symbol| symbol.text == EOF)
      .chain(
        context
          .grammar()
          .modes
          .iter()
          .filter(|mode| mode.text == DEFAULT_MODE),
      )
      .map(|symbol| {
        Diagnostic::new(
          format!("`{}` is a reserved name", symbol.text),
          symbol.range(),
        )
      })
      .collect()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn reserved() {
    AnalyzerTest::new("grammar foo; token eof = /bar/; Baz = eof;")
      .error("`eof` is a reserved name", 19..22)
      .run();
  }

  #[test]
  fn reserved_mode() {
    AnalyzerTest::new("grammar foo; mode default;")
      .error("`default` is a reserved name", 18..25)
      .run();
  }
}
