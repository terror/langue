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
  fn messages(
    &self,
    source: &str,
  ) -> Result<Option<(PathBuf, String, Vec<Diagnostic>)>> {
    let Some((path, text)) = messages_file(&self.grammar)? else {
      return Ok(None);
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

    Ok(Some((path, text, diagnostics)))
  }

  pub(crate) fn run(self) -> Result {
    let bundle = Bundle::load(&self.grammar).context(error::Read {
      path: &self.grammar,
    })?;

    let diagnostics = if bundle.diagnostics().is_empty() {
      let (_, unresolved) = bundle.languages();
      langue::check(bundle.text())
        .into_iter()
        .chain(unresolved)
        .collect()
    } else {
      bundle.diagnostics().to_vec()
    };

    let invalid = diagnostics.iter().any(Diagnostic::is_error);

    let messages = if invalid {
      None
    } else {
      self.messages(bundle.text())?
    };

    let files = bundle.files(diagnostics);

    match self.output {
      OutputFormat::Human => {
        for (path, source, diagnostics) in &files {
          report(path, source, diagnostics)?;
        }

        if let Some((path, text, diagnostics)) = &messages {
          report(path, text, diagnostics)?;
        }
      }
      OutputFormat::Json => {
        let json = Diagnostics::files(&files, &[]);

        let json = match &messages {
          Some((_, text, diagnostics)) => json.messages(text, diagnostics),
          None => json,
        };

        print_json(&json)?;
      }
    }

    ensure!(!invalid, error::Invalid { path: self.grammar });

    if let Some((path, _, diagnostics)) = messages {
      ensure!(
        !diagnostics.iter().any(Diagnostic::is_error),
        error::Messages { path }
      );
    }

    Ok(())
  }
}
