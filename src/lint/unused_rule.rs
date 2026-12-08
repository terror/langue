use super::*;

define_lint! {
  UnusedRuleLint {
    severity: Warning,
  }
}

impl UnusedRuleLint {
  fn run(context: &Context) -> Vec<Diagnostic> {
    let grammar = context.grammar();

    let rules = &grammar.rules;

    let Some(entry) = grammar.entry() else {
      return Vec::new();
    };

    let mut reachable = HashSet::from([entry.name.text]);

    let mut stack = vec![entry];

    while let Some(rule) = stack.pop() {
      for reference in rule.references() {
        if let Some(referenced) = context.rule(reference.text)
          && reachable.insert(reference.text)
        {
          stack.push(referenced);
        }
      }
    }

    rules
      .iter()
      .filter(|rule| !reachable.contains(rule.name.text))
      .map(|rule| {
        Diagnostic::new(
          format!("unused rule `{}`", rule.name.text),
          rule.name.range(),
        )
      })
      .collect()
  }
}

#[cfg(test)]
mod tests {
  use {super::*, indoc::indoc};

  #[test]
  fn entry() {
    AnalyzerTest::new(indoc! {"
      grammar foo;
      Bar = 'baz';
      ^^^ warning: unused rule `Bar`
      Qux @entry = 'quux';
    "})
    .run();
  }

  #[test]
  fn reachable() {
    AnalyzerTest::new("grammar foo; Bar = Baz; Baz = Qux; Qux = 'quux';").run();
  }

  #[test]
  fn unreachable() {
    AnalyzerTest::new(indoc! {"
      grammar foo;
      Bar = 'baz';
      Qux = 'quux';
      ^^^ warning: unused rule `Qux`
    "})
    .run();
  }
}
