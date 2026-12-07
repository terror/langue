use super::*;

#[derive(Debug, Parser)]
pub(crate) struct TreeSitter {
  grammar: PathBuf,
  output: PathBuf,
}

impl TreeSitter {
  pub(crate) fn run(self) -> Result {
    let tree_sitter = grammar(&self.grammar, langue::tree_sitter)?;

    let queries = self.output.join("queries");

    fs::create_dir_all(&queries).context(error::Write { path: &queries })?;

    for (path, contents) in [
      (self.output.join("grammar.js"), tree_sitter.grammar),
      (queries.join("highlights.scm"), tree_sitter.highlights),
    ] {
      fs::write(&path, contents).context(error::Write { path })?;
    }

    Ok(())
  }
}
