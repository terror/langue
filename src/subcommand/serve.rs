use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Serve {
  grammar: PathBuf,
}

impl Serve {
  pub(crate) fn run(self) -> Result {
    let language = language(&self.grammar)?;

    tokio::runtime::Runtime::new()
      .context(error::Runtime)?
      .block_on(Server::run(language, ()));

    Ok(())
  }
}
