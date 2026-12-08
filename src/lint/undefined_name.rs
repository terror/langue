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
      .filter(|reference| !symbols.contains(reference.text))
      .map(|reference| {
        let name = reference.text;

        Diagnostic::new(
          format!("undefined rule or token `{name}`"),
          reference.range(),
        )
        .help(format!(
          "define a rule, such as `{name} = 'foo';`, or a token, such as `token {name} = /foo/;`"
        ))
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
      .help("define a rule, such as `baz = 'foo';`, or a token, such as `token baz = /foo/;`")
      .run();
  }
}
