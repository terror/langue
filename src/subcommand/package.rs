use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Package {
  editor: Editor,
  grammar: PathBuf,
  #[arg(long, short)]
  output: Option<PathBuf>,
  #[arg(long)]
  server: Option<String>,
}

impl Package {
  fn output(&self) -> PathBuf {
    if let Some(output) = &self.output {
      return output.clone();
    }

    let mut directory = OsString::from(format!("{}-", self.editor));

    directory.push(self.grammar.file_stem().unwrap_or_default());

    directory.into()
  }

  pub(crate) fn run(self) -> Result {
    let output = self.output();

    let root =
      path::absolute(&output).context(error::Absolute { path: &output })?;

    let root = root.to_str().context(error::Unicode { path: &root })?;

    language(&self.grammar)?;

    let messages = messages_file(&self.grammar)?.map(|(_, text)| text);

    let artifacts = bundle(&self.grammar, |bundle| {
      let (source, languages) = bundle.package();

      let artifacts = self.editor.package(
        &source,
        messages.as_deref(),
        &languages,
        root,
        self.server.as_deref(),
      )?;

      Ok((artifacts, Vec::new()))
    })?;

    write(&output, artifacts)
  }
}
