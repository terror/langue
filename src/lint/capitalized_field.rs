use super::*;

define_lint! {
  CapitalizedFieldLint {
    severity: Warning,
  }
}

impl CapitalizedFieldLint {
  fn run(context: &Context) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();

    for rule in &context.grammar().rules {
      rule.walk(&mut |expression| {
        let Expression::Field { name, .. } = expression else {
          return;
        };

        if !name.text.starts_with(|c: char| c.is_ascii_uppercase()) {
          return;
        }

        diagnostics.push(
          Diagnostic::new(
            format!("field `{}` is capitalized like a label", name.text),
            name.range(),
          )
          .help("only alternatives of a rule can be labeled, so inside a group this names a field; move the alternatives into a rule of their own, such as `Tail = Call: '(' ')' | Assign: '=' Expr;`, or write the field in lowercase"),
        );
      });
    }

    diagnostics
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn capitalized() {
    AnalyzerTest::new("grammar foo; Bar = 'baz' (Qux: 'quux' | 'corge');")
      .warning("field `Qux` is capitalized like a label", 26..29)
      .help("only alternatives of a rule can be labeled, so inside a group this names a field; move the alternatives into a rule of their own, such as `Tail = Call: '(' ')' | Assign: '=' Expr;`, or write the field in lowercase")
      .run();
  }

  #[test]
  fn lowercase() {
    AnalyzerTest::new("grammar foo; Bar = Baz: qux:'quux';").run();
  }
}
