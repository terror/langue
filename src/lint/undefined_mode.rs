use super::*;

define_lint! {
  UndefinedModeLint {
    severity: Error,
  }
}

impl UndefinedModeLint {
  fn run(context: &Context) -> Vec<Diagnostic> {
    let grammar = context.grammar();

    let modes = iter::once(DEFAULT_MODE)
      .chain(grammar.modes.iter().map(|mode| mode.text))
      .collect::<HashSet<&str>>();

    grammar
      .annotations()
      .into_iter()
      .flat_map(|(_, annotation)| match annotation.directive() {
        Some(Directive::Mode { modes }) => modes,
        Some(Directive::Push { mode }) => vec![mode],
        _ => Vec::new(),
      })
      .filter(|mode| !modes.contains(mode.text))
      .map(|mode| {
        Diagnostic::new(format!("undefined mode `{}`", mode.text), mode.range())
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
      "grammar foo; mode bar; token baz = /qux/ @push(bar); token quux = /corge/ @mode(default | bar) @pop; Grault = baz quux;",
    )
    .run();
  }

  #[test]
  fn undefined() {
    AnalyzerTest::new("grammar foo; token bar = /baz/ @push(qux); Quux = bar;")
      .error("undefined mode `qux`", 37..40)
      .run();
  }
}
