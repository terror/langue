use super::*;

pub fn generate(source: &str) -> Result<String, Vec<Diagnostic>> {
  let grammar = Parser::parse(source)?;

  let context = Context::new(&grammar);

  Generator::generate(&context, &Language::new(&context)?)
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn mixed() {
    assert_eq!(
      generate("grammar foo; Bar = Baz: 'baz' | 'qux';"),
      Err(vec![Diagnostic::new(
        "cannot generate `Bar`: rule mixes labeled and unlabeled alternatives",
        13..16,
      )]),
    );
  }
}
