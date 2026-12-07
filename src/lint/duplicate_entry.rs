use super::*;

define_lint! {
  DuplicateEntryLint {
    severity: Error,
  }
}

impl DuplicateEntryLint {
  fn run(context: &Context) -> Vec<Diagnostic> {
    context
      .grammar()
      .entries()
      .skip(1)
      .map(|annotation| {
        Diagnostic::new(
          "duplicate `@entry` annotation",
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
  fn duplicate() {
    AnalyzerTest::new("grammar foo; Bar @entry = Qux; Qux @entry = 'baz';")
      .error("duplicate `@entry` annotation", 36..41)
      .run();
  }
}
