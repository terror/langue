use super::*;

#[derive(Debug, PartialEq)]
pub struct TreeSitter {
  pub grammar: String,
  pub highlights: String,
}

pub fn tree_sitter(source: &str) -> Result<TreeSitter, Vec<Diagnostic>> {
  let language = source.parse::<Language>()?;

  let grammar = Parser::parse(source)?;

  Ok(TreeSitter {
    grammar: TreeSitterGrammar::new(&grammar).to_string(),
    highlights: TreeSitterHighlights {
      grammar: &grammar,
      language: &language,
    }
    .to_string(),
  })
}
