use super::*;

pub(crate) struct Analyzer;

impl Analyzer {
  pub(crate) fn analyze(context: &Context) -> Vec<Diagnostic> {
    let mut diagnostics = Lint::iter()
      .flat_map(|lint| {
        lint
          .run(context)
          .into_iter()
          .map(move |diagnostic| Diagnostic {
            code: Some(lint.code()),
            severity: lint.severity(),
            ..diagnostic
          })
      })
      .collect::<Vec<Diagnostic>>();

    diagnostics.sort_by(|a, b| {
      a.range
        .start
        .cmp(&b.range.start)
        .then_with(|| a.message.cmp(&b.message))
    });

    diagnostics
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn codes() {
    assert_eq!(
      Analyzer::analyze(&Context::new(
        &Parser::parse("grammar foo; Bar = Bar;").unwrap()
      ))
      .into_iter()
      .map(|diagnostic| diagnostic.code)
      .collect::<Vec<Option<&str>>>(),
      [Some("unproductive_rule"), Some("left_recursion")],
    );
  }

  #[test]
  fn diagnostics_are_sorted_by_position() {
    AnalyzerTest::new("grammar foo; Qux = Qux; Bar = baz;")
      .error("rule `Qux` can never match", 13..16)
      .help("every alternative of `Qux` needs a rule that can never match, such as `Qux` itself; add an alternative without one, or make the recursion optional with `?` or `*`")
      .error("rule `Qux` is left-recursive", 13..16)
      .help("use repetition, such as `Item (',' Item)*`, or for an operator, label the alternative and add `@prec`, such as `Add: lhs:Qux '+' rhs:Qux @prec(1, left)`")
      .warning("unused rule `Bar`", 24..27)
      .error("undefined rule or token `baz`", 30..33)
      .help("define a rule, such as `baz = 'foo';`, or a token, such as `token baz = /foo/;`")
      .run();
  }
}
