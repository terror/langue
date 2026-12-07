use super::*;

pub fn tree_sitter(source: &str) -> Result<String, Vec<Diagnostic>> {
  source.parse::<Language>()?;

  let grammar = Parser::parse(source)?;

  Ok(TreeSitterGrammar::new(&grammar).to_string())
}
