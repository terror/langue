use super::*;

define_lint! {
  UndefinedKindLint {
    severity: Error,
  }
}

impl UndefinedKindLint {
  fn run(context: &Context) -> Vec<Diagnostic> {
    let grammar = context.grammar();

    let kinds = grammar
      .kinds
      .iter()
      .map(|kind| kind.name.text)
      .collect::<HashSet<&str>>();

    grammar
      .annotations()
      .into_iter()
      .flat_map(|(_, annotation)| match annotation.directive() {
        Some(Directive::Def { kind, .. }) => vec![kind],
        Some(Directive::Ref { kinds }) => kinds,
        _ => Vec::new(),
      })
      .filter(|kind| !kinds.contains(kind.text))
      .map(|kind| {
        Diagnostic::new(format!("undefined kind `{}`", kind.text), kind.range())
      })
      .collect()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn defined() {
    AnalyzerTest::new(
      "grammar foo; kind bar: hoisted; token baz = /qux/; Quux = baz @def(bar) baz @ref(bar | bar);",
    )
    .run();
  }

  #[test]
  fn undefined() {
    AnalyzerTest::new("grammar foo; token bar = /baz/; Qux = bar @ref(quux);")
      .error("undefined kind `quux`", 47..51)
      .run();
  }
}
