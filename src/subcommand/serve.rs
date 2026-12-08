use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Serve {
  grammar: Option<PathBuf>,
}

impl Serve {
  pub(crate) fn run(self) -> Result {
    match self.grammar {
      Some(path) => Server::run(grammar(&path, str::parse::<Language>)?, ()),
      None => Server::run(
        compile(
          Path::new("langue.langue"),
          include_str!("../../examples/langue.langue"),
          str::parse::<Language>,
        )?,
        Checker,
      ),
    }
    .context(error::Serve)
  }
}
