use super::*;

define_lint! {
  UnknownAnnotationLint {
    severity: Error,
  }
}

impl UnknownAnnotationLint {
  fn run(context: &Context) -> Vec<Diagnostic> {
    context
      .grammar()
      .annotations()
      .into_iter()
      .filter(|annotation| {
        !matches!(
          annotation.name.text,
          "def" | "entry" | "highlight" | "prec" | "ref" | "scope"
        )
      })
      .map(|annotation| {
        Diagnostic::new(
          format!("unknown annotation `{}`", annotation.name.text),
          annotation.name.range(),
        )
      })
      .collect()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn known() {
    AnalyzerTest::new(
      "grammar foo; token bar = /baz/ @highlight(keyword); Qux @scope @entry = bar;",
    )
    .run();
  }

  #[test]
  fn rule() {
    AnalyzerTest::new("grammar foo; Bar @baz = 'qux';")
      .error("unknown annotation `baz`", 18..21)
      .run();
  }

  #[test]
  fn token() {
    AnalyzerTest::new("grammar foo; token bar = /baz/ @qux;")
      .error("unknown annotation `qux`", 32..35)
      .run();
  }
}
