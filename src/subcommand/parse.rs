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

    print(language.tree(&language.parse(&text)))
  }
}
