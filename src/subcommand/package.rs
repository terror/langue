use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Package {
  editor: Editor,
  grammar: PathBuf,
  #[arg(long, short)]
  output: Option<PathBuf>,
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
    let artifacts =
      grammar(&self.grammar, |source| self.editor.package(source))?;

    write(&self.output(), artifacts)
  }
}
