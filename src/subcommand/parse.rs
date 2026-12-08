use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Parse {
  grammar: PathBuf,
  input: Option<PathBuf>,
  #[arg(
    long,
    help = "Replace syntax error messages with those in a messages file"
  )]
  messages: Option<PathBuf>,
  #[arg(long = "format", value_enum, default_value_t, help = "Output format")]
  output: OutputFormat,
}

impl Parse {
  pub(crate) fn run(self) -> Result {
    let mut language = grammar(&self.grammar, str::parse::<Language>)?;

    messages(&mut language, self.messages.as_deref())?;

    let text = input(self.input.as_deref())?;

    let path = self.input.unwrap_or_else(|| PathBuf::from("<stdin>"));

    let parse = language.parse(&text);

    match self.output {
      OutputFormat::Human => {
        print(language.tree(&parse))?;

        if !parse.errors.is_empty() {
          report(&path, &text, &parse.errors)?;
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
