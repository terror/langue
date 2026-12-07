use super::*;

define_lint! {
  InvalidLiteralLint {
    severity: Error,
  }
}

impl InvalidLiteralLint {
  fn run(context: &Context) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();

    let mut literals = HashMap::new();

    for rule in &context.grammar().rules {
      rule.walk(&mut |expression| {
        let Expression::Literal(token) = expression else {
          return;
        };

        let text = token.unescape();

        if text.is_empty() {
          diagnostics.push(Diagnostic::new("empty literal", token.range()));
          return;
        }

        let first = literals.entry(text).or_insert(*token);

        if first.text != token.text {
          diagnostics.push(Diagnostic::new(
            format!(
              "literal `{}` is equivalent to `{}`",
              token.text, first.text
            ),
            token.range(),
          ));
        }
      });
    }

    diagnostics
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn invalid() {
    #[track_caller]
    fn case(text: &str, message: &str, range: Range<usize>) {
      AnalyzerTest::new(text).error(message, range).run();
    }

    case("grammar foo; Bar = '';", "empty literal", 19..21);

    case(
      r"grammar foo; Bar = 'baz' '\baz' 'baz';",
      r"literal `'\baz'` is equivalent to `'baz'`",
      25..31,
    );
  }
}
