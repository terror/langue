use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Format {
  grammar: PathBuf,
  input: Option<PathBuf>,
}

impl Format {
  pub(crate) fn run(self) -> Result {
    let language = language(&self.grammar)?;

    let text = match &self.input {
      Some(path) => fs::read_to_string(path).context(error::Input { path })?,
      None => io::read_to_string(io::stdin()).context(error::Stdin)?,
    };

    let path = self.input.unwrap_or_else(|| PathBuf::from("<stdin>"));

    let formatted = match language.format(&text) {
      Ok(formatted) => formatted,
      Err(diagnostics) => {
        report(&path, &text, &diagnostics)?;
        return error::Format { path }.fail();
      }
    };

    if let Err(source) = write!(io::stdout(), "{formatted}")
      && source.kind() != io::ErrorKind::BrokenPipe
    {
      return Err(error::Stdout.into_error(source));
    }

    Ok(())
  }
}
