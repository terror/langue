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
    let artifacts =
      grammar(&self.grammar, |source| self.backend.generate(source))?;

    let Some(output) = self.output else {
      let [artifact] = artifacts.as_slice() else {
        return error::Output {
          backend: self.backend,
        }
        .fail();
      };

      return print(&artifact.contents);
    };

    for artifact in artifacts {
      let path = output.join(artifact.path);

      if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).context(error::Write { path: parent })?;
      }

      fs::write(&path, artifact.contents).context(error::Write { path })?;
    }

    Ok(())
  }
}
