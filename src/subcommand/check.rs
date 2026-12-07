use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Check {
  grammar: PathBuf,
}

impl Check {
  pub(crate) fn run(self) -> Result {
    let source = fs::read_to_string(&self.grammar).context(error::Read {
      path: &self.grammar,
    })?;

    let diagnostics = langue::check(&source);

    report(&self.grammar, &source, &diagnostics)?;

    ensure!(
      !diagnostics.iter().any(Diagnostic::is_error),
      error::Invalid { path: self.grammar }
    );

    Ok(())
  }
}
