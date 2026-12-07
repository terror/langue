use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Check {
  grammar: PathBuf,
}

impl Check {
  pub(crate) fn run(self) -> Result {
    fs::read_to_string(&self.grammar)
      .context(error::Read { path: self.grammar })?;

    Ok(())
  }
}
