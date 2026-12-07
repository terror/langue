use super::*;

pub fn generate(source: &str) -> Result<String, Vec<Diagnostic>> {
  let language = source.parse::<Language>()?;

  let grammar = Parser::parse(source)?;

  Generator::generate(&grammar, &language)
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
