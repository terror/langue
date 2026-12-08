use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Generate {
  backend: Backend,
  grammar: PathBuf,
  #[arg(long, short)]
  output: Option<PathBuf>,
}

impl Generate {
  pub(crate) fn run(self) -> Result {
    language(&self.grammar)?;

    let messages = messages_file(&self.grammar)?.map(|(_, text)| text);

    let artifacts = grammar(&self.grammar, |source| {
      self.backend.generate(source, messages.as_deref())
    })?;

    let Some(output) = self.output else {
      let [artifact] = artifacts.as_slice() else {
        return error::Output {
          backend: self.backend,
        }
        .fail();
      };

      return print(&artifact.contents);
    };

    write(&output, artifacts)
  }
}
