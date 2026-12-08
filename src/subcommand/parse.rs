use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Parse {
  grammar: PathBuf,
  input: Option<PathBuf>,
  #[arg(long = "format", value_enum, default_value_t, help = "Output format")]
  output: OutputFormat,
}

impl Parse {
  pub(crate) fn run(self) -> Result {
    let language = language(&self.grammar)?;

    let text = input(self.input.as_deref())?;

    let path = self.input.unwrap_or_else(|| PathBuf::from("<stdin>"));

    let parse = language.parse(&text);

    match self.output {
      OutputFormat::Human => {
        print(language.tree(&parse))?;

        if !parse.errors.is_empty() {
          report(&path, &text, &language.repair(&text, &parse, &parse.errors))?;
        }
      }
      OutputFormat::Json => {
        print_json(&SyntaxTree::new(&language, &text, &parse))?;
      }
    }

    ensure!(parse.errors.is_empty(), error::Parse { path });

    Ok(())
  }
}
