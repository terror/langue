use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Serve {
  grammar: Option<PathBuf>,
}

impl Serve {
  pub(crate) fn run(self) -> Result {
    match self.grammar {
      Some(path) => Server::run(language(&path)?, ()),
      None => Server::run(
        compile(
          Path::new("langue.langue"),
          LANGUE_GRAMMAR,
          str::parse::<Language>,
        )?,
        Checker,
      ),
    }
    .context(error::Serve)
  }
}
