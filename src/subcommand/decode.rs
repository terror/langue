use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Decode {
  grammar: PathBuf,
  input: Option<PathBuf>,
  #[arg(long = "token", help = "Check whether <TOKEN> may follow the input")]
  tokens: Vec<String>,
}

impl Decode {
  pub(crate) fn run(self) -> Result {
    let language = language(&self.grammar)?;

    let text = input(self.input.as_deref())?;

    let decoding =
      Decoding::new(&language, &text, &self.tokens).context(error::Decode {
        path: &self.grammar,
      })?;

    print_json(&decoding)
  }
}
