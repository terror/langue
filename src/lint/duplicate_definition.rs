use super::*;

define_lint! {
  DuplicateDefinitionLint {
    severity: Error,
  }
}

impl DuplicateDefinitionLint {
  fn duplicates(names: &[Token]) -> Vec<Diagnostic> {
    let mut seen = HashSet::new();

    names
      .iter()
      .filter(|name| !seen.insert(name.text))
      .map(|name| {
        Diagnostic::new(
          format!("duplicate definition of `{}`", name.text),
          name.range(),
        )
      })
      .collect()
  }

  fn run(context: &Context) -> Vec<Diagnostic> {
    let mut diagnostics = Self::duplicates(
      &context
        .grammar()
        .kinds
        .iter()
        .map(|kind| kind.name)
        .collect::<Vec<Token>>(),
    );
    diagnostics.extend(Self::duplicates(&context.grammar().modes));
    diagnostics.extend(Self::duplicates(context.symbols()));
    diagnostics
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn kind() {
    AnalyzerTest::new("grammar foo; kind bar: hoisted; kind bar: sequential;")
      .error("duplicate definition of `bar`", 37..40)
      .run();
  }

  #[test]
  fn kinds_and_tokens_are_separate() {
    AnalyzerTest::new(
      "grammar foo; kind bar: hoisted; token bar = /baz/; Qux = bar;",
    )
    .run();
  }

  #[test]
  fn rule_and_token() {
    AnalyzerTest::new("grammar foo; token Bar = /baz/; Bar = 'qux';")
      .error("duplicate definition of `Bar`", 32..35)
      .run();
  }

  #[test]
  fn token_and_trivia() {
    AnalyzerTest::new("grammar foo; token bar = /baz/; trivia bar = /qux/;")
      .error("duplicate definition of `bar`", 39..42)
      .run();
  }
}
