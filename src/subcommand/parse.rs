use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Parse {
  grammar: PathBuf,
  input: Option<PathBuf>,
}

impl Parse {
  pub(crate) fn run(self) -> Result {
    let source = fs::read_to_string(&self.grammar).context(error::Read {
      path: &self.grammar,
    })?;

    let language = match source.parse::<Language>() {
      Ok(language) => language,
      Err(diagnostics) => {
        report(&self.grammar, &source, &diagnostics)?;
        return error::Invalid { path: self.grammar }.fail();
      }
    };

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
