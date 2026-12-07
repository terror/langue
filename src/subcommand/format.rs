use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Format {
  grammar: PathBuf,
  input: Option<PathBuf>,
}

impl Format {
  pub(crate) fn run(self) -> Result {
    let language = grammar(&self.grammar, str::parse::<Language>)?;

    let text = input(self.input.as_deref())?;

    let path = self.input.unwrap_or_else(|| PathBuf::from("<stdin>"));

    match language.format(&text) {
      Ok(formatted) => print(formatted),
      Err(diagnostics) => {
        report(&path, &text, &diagnostics)?;
        error::Format { path }.fail()
      }
    }
  }
}
