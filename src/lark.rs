use super::*;

pub fn lark(source: &str) -> Result<String, Vec<Diagnostic>> {
  let grammar = Parser::parse(source)?;

  if let Some(mode) = grammar.modes.first() {
    return Err(vec![Diagnostic::new(
      "cannot export grammars with lexer modes to Lark",
      mode.range(),
    )]);
  }

  let context = Context::new(&grammar);

  let language = Language::new(&context)?;

  Ok(
    LarkGrammar {
      context: &context,
      language: &language,
    }
    .to_string(),
  )
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn modes() {
    assert_eq!(
      lark("grammar foo; mode bar; token baz = /qux/; Quux = baz;"),
      Err(vec![Diagnostic::new(
        "cannot export grammars with lexer modes to Lark",
        18..21,
      )]),
    );
  }
}
