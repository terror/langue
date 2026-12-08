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
  fn messages(&self, source: &str) -> Result {
    let Some((path, text)) = messages_file(&self.grammar)? else {
      return Ok(());
    };

    let mut language = compile(&self.grammar, source, str::parse::<Language>)?;

    let mut diagnostics = language.messages(&text);

    if diagnostics.is_empty() {
      for state in Catalogue::new(&language, 0, 100).states {
        let Some(example) = state.example.filter(|_| !state.custom) else {
          continue;
        };

        let example = if example.is_empty() {
          "empty input".into()
        } else {
          format!("`{example}`")
        };

        diagnostics.push(
          Diagnostic::warning(
            format!(
              "error state in `{}` reached by {example} has no message",
              state.rule,
            ),
            text.len()..text.len(),
          )
          .code("missing_message"),
        );
      }
    }

    report(&path, &text, &diagnostics)?;

    ensure!(
      !diagnostics.iter().any(Diagnostic::is_error),
      error::Messages { path }
    );

    Ok(())
  }

  pub(crate) fn run(self) -> Result {
    let source = fs::read_to_string(&self.grammar).context(error::Read {
      path: &self.grammar,
    })?;

    let diagnostics = langue::check(&source);

    match self.output {
      OutputFormat::Human => report(&self.grammar, &source, &diagnostics),
      OutputFormat::Json => {
        print_json(&Diagnostics::new(&source, &diagnostics))
      }
    }?;

    ensure!(
      !diagnostics.iter().any(Diagnostic::is_error),
      error::Invalid { path: self.grammar }
    );

    self.messages(&source)
  }
}
