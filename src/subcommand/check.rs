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

      let (kind, color) = match diagnostic.severity {
        Severity::Error => ("error", Color::Red),
        Severity::Warning => ("warning", Color::Yellow),
      };

      Report::build(ReportKind::Custom(kind, color), span.clone())
        .with_config(Config::new().with_index_type(IndexType::Byte))
        .with_message(&diagnostic.message)
        .with_label(
          Label::new(span)
            .with_color(color)
            .with_message(&diagnostic.message),
        )
        .with_labels(diagnostic.labels.iter().map(|label| {
          Label::new((path.as_str(), label.range.clone()))
            .with_color(Color::Blue)
            .with_message(&label.message)
        }))
        .finish()
        .eprint((path.as_str(), Source::from(&source)))
        .context(error::Print)?;
    }

    ensure!(
      diagnostics
        .iter()
        .all(|diagnostic| diagnostic.severity != Severity::Error),
      error::Invalid { path: self.grammar }
    );

    Ok(())
  }
}
