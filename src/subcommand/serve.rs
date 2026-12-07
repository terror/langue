use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Serve {
  grammar: Option<PathBuf>,
}

impl Serve {
  pub(crate) fn run(self) -> Result {
    let runtime = tokio::runtime::Runtime::new().context(error::Runtime)?;

    match self.grammar {
      Some(grammar) => runtime.block_on(Server::run(language(&grammar)?, ())),
      None => runtime.block_on(Server::run(
        compile(
          Path::new("langue.langue"),
          include_str!("../../examples/langue.langue"),
        )?,
        Checker,
      )),
    }

    Ok(())
  }
}
