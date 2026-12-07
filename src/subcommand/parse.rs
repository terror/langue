use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Parse {
  grammar: PathBuf,
  input: Option<PathBuf>,
}

impl Parse {
  pub(crate) fn run(self) -> Result {
    let language = language(&self.grammar)?;

    let text = match &self.input {
      Some(path) => fs::read_to_string(path).context(error::Input { path })?,
      None => io::read_to_string(io::stdin()).context(error::Stdin)?,
    };

    if let Err(source) =
      write!(io::stdout(), "{}", language.tree(&language.parse(&text)))
      && source.kind() != io::ErrorKind::BrokenPipe
    {
      return Err(error::Stdout.into_error(source));
    }

    Ok(())
  }
}
