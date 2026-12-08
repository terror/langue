use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Format {
  grammar: PathBuf,
  input: Option<PathBuf>,
  #[arg(long = "format", value_enum, default_value_t, help = "Output format")]
  output: OutputFormat,
}

impl Format {
  pub(crate) fn run(self) -> Result {
    let language = grammar(&self.grammar, str::parse::<Language>)?;

    let text = input(self.input.as_deref())?;

    let path = self.input.unwrap_or_else(|| PathBuf::from("<stdin>"));

    let result = langue::format(&language, &text);

    match (self.output, &result) {
      (OutputFormat::Human, Ok(formatted)) => print(formatted)?,
      (OutputFormat::Human, Err(diagnostics)) => {
        report(&path, &text, diagnostics)?;
      }
      (OutputFormat::Json, _) => {
        print_json(&Formatted::new(&text, &result))?;
      }
    }

    ensure!(result.is_ok(), error::Format { path });

    Ok(())
  }
}
