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
    diagnostics.extend(Self::duplicates(&Self::symbols(context)));
    diagnostics
  }

  fn symbols<'src>(context: &Context<'_, 'src>) -> Vec<Token<'src>> {
    let mut labels = HashSet::new();

    let mut symbols = context.symbols().to_vec();

    symbols.extend(
      context
        .grammar()
        .rules
        .iter()
        .flat_map(|rule| &rule.alternatives)
        .filter_map(|alternative| alternative.label)
        .filter(|label| labels.insert(label.text)),
    );

    symbols.sort_by_key(|symbol| symbol.offset);

    symbols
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
  fn label() {
    #[track_caller]
    fn case(text: &str, name: &str, range: Range<usize>) {
      AnalyzerTest::new(text)
        .error(&format!("duplicate definition of `{name}`"), range)
        .run();
    }

    case(
      "grammar foo; token Bar = /baz/; Qux = Bar: 'quux' | Corge: Bar;",
      "Bar",
      38..41,
    );
    case(
      "grammar foo; Bar = Baz: 'qux' | Quux: 'corge' Baz; Baz = 'grault';",
      "Baz",
      51..54,
    );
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
