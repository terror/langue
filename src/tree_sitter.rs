use super::*;

#[derive(Debug, PartialEq)]
pub struct TreeSitter {
  pub grammar: String,
  pub highlights: String,
}

pub fn tree_sitter(source: &str) -> Result<TreeSitter, Vec<Diagnostic>> {
  let grammar = Parser::parse(source)?;

  let context = Context::new(&grammar);

  let language = Language::new(&context)?;

  Ok(TreeSitter {
    grammar: TreeSitterGrammar { context: &context }.to_string(),
    highlights: TreeSitterHighlights {
      grammar: &grammar,
      language: &language,
    }
    .to_string(),
  })
}
