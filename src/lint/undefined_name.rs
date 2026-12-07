use super::*;

define_lint! {
  UndefinedNameLint {
    severity: Error,
  }
}

impl UndefinedNameLint {
  fn run(context: &Context) -> Vec<Diagnostic> {
    let symbols = context
      .symbols()
      .iter()
      .map(|symbol| symbol.text)
      .collect::<HashSet<&str>>();

    context
      .grammar()
      .rules
      .iter()
      .flat_map(Rule::references)
      .filter(|reference| {
        reference.text != EOF && !symbols.contains(reference.text)
      })
      .map(|reference| {
        Diagnostic::new(
          format!("undefined rule or token `{}`", reference.text),
          reference.range(),
        )
      })
      .collect()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn eof() {
    AnalyzerTest::new("grammar foo; Bar = 'baz' eof;").run();
  }

  #[test]
  fn undefined() {
    AnalyzerTest::new("grammar foo; Bar = baz;")
      .error("undefined rule or token `baz`", 19..22)
      .run();
  }
}
