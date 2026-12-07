use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Check {
  grammar: PathBuf,
}

impl Check {
  pub(crate) fn run(self) -> Result {
    let source = fs::read_to_string(&self.grammar).context(error::Read {
      path: &self.grammar,
    })?;

    let diagnostics = langue::check(&source);

    let path = self.grammar.display().to_string();

    for diagnostic in &diagnostics {
      let span = (path.as_str(), diagnostic.range.clone());

      Report::build(ReportKind::Custom("error", Color::Red), span.clone())
        .with_config(Config::new().with_index_type(IndexType::Byte))
        .with_message(&diagnostic.message)
        .with_label(
          Label::new(span)
            .with_color(Color::Red)
            .with_message(&diagnostic.message),
        )
        .finish()
        .eprint((path.as_str(), Source::from(&source)))
        .context(error::Print)?;
    }

    ensure!(
      diagnostics.is_empty(),
      error::Invalid { path: self.grammar }
    );

    Ok(())
  }
}
