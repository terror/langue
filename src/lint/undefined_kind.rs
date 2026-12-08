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
      .filter_map(|(_, annotation)| annotation.directive())
      .flat_map(Directive::kinds)
      .filter(|kind| !kinds.contains(kind.text))
      .map(|kind| {
        let name = kind.text;

        Diagnostic::new(format!("undefined kind `{name}`"), kind.range())
          .help(format!(
            "declare it, such as `kind {name}: sequential;` or `kind {name}: hoisted;`"
          ))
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
      .help(
        "declare it, such as `kind quux: sequential;` or `kind quux: hoisted;`",
      )
      .run();
  }
}
