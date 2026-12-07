use super::*;

#[derive(Debug, Parser)]
pub(crate) struct TreeSitter {
  grammar: PathBuf,
  output: PathBuf,
}

impl TreeSitter {
  pub(crate) fn run(self) -> Result {
    let source = fs::read_to_string(&self.grammar).context(error::Read {
      path: &self.grammar,
    })?;

    let tree_sitter = match langue::tree_sitter(&source) {
      Ok(tree_sitter) => tree_sitter,
      Err(diagnostics) => {
        report(&self.grammar, &source, &diagnostics)?;
        return error::Invalid { path: self.grammar }.fail();
      }
    };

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
