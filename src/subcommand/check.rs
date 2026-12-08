use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Check {
  grammar: PathBuf,
  #[arg(
    long = "format",
    value_enum,
    default_value_t,
    help = "Diagnostic output format"
  )]
  output: OutputFormat,
}

impl Check {
  pub(crate) fn run(self) -> Result {
    let source = fs::read_to_string(&self.grammar).context(error::Read {
      path: &self.grammar,
    })?;

    let diagnostics = langue::check(&source);

    match self.output {
      OutputFormat::Human => report(&self.grammar, &source, &diagnostics),
      OutputFormat::Json => print(format!(
        "{:#}\n",
        json!({ "diagnostics": json_diagnostics(&source, &diagnostics) })
      )),
    }?;

    ensure!(
      !diagnostics.iter().any(Diagnostic::is_error),
      error::Invalid { path: self.grammar }
    );

    Ok(())
  }
}
