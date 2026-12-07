use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Generate {
  grammar: PathBuf,
}

impl Generate {
  pub(crate) fn run(self) -> Result {
    print(grammar(&self.grammar, langue::generate)?)
  }
}
