use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Generate {
  grammar: PathBuf,
}

impl Generate {
  pub(crate) fn run(self) -> Result {
    let source = fs::read_to_string(&self.grammar).context(error::Read {
      path: &self.grammar,
    })?;

    let output = match langue::generate(&source) {
      Ok(output) => output,
      Err(diagnostics) => {
        report(&self.grammar, &source, &diagnostics)?;
        return error::Invalid { path: self.grammar }.fail();
      }
    };

    if let Err(source) = write!(io::stdout(), "{output}")
      && source.kind() != io::ErrorKind::BrokenPipe
    {
      return Err(error::Stdout.into_error(source));
    }

    Ok(())
  }
}
