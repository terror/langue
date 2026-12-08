use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Parse {
  grammar: PathBuf,
  input: Option<PathBuf>,
}

impl Parse {
  pub(crate) fn run(self) -> Result {
    let language = grammar(&self.grammar, str::parse::<Language>)?;

    let text = input(self.input.as_deref())?;

    let parse = language.parse(&text);

    print(language.tree(&parse))?;

    if parse.errors.is_empty() {
      return Ok(());
    }

    let path = self.input.unwrap_or_else(|| PathBuf::from("<stdin>"));

    report(&path, &text, &parse.errors)?;

    error::Parse { path }.fail()
  }
}
