use super::*;

pub fn lark(source: &str) -> Result<String, Vec<Diagnostic>> {
  let grammar = Parser::parse(source)?;

  let context = Context::new(&grammar);

  Language::new(&context)?;

  Ok(LarkGrammar { context: &context }.to_string())
}
