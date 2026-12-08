use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Merge {
  #[arg(index = 2)]
  base: PathBuf,
  #[arg(index = 1)]
  grammar: PathBuf,
  #[arg(index = 3)]
  ours: PathBuf,
  #[arg(long, help = "Write the merged text to <OUTPUT>")]
  output: Option<PathBuf>,
  #[arg(index = 4)]
  theirs: PathBuf,
}

impl Merge {
  pub(crate) fn run(self) -> Result {
    let language = language(&self.grammar)?;

    let base = input(Some(&self.base))?;

    let ours = input(Some(&self.ours))?;

    let theirs = input(Some(&self.theirs))?;

    let merge = Merger::new(&language).merge(&base, &ours, &theirs);

    match &self.output {
      Some(path) => {
        fs::write(path, &merge.text).context(error::Write { path })?;
      }
      None => print(&merge.text)?,
    }

    ensure!(
      merge.conflicts == 0,
      error::Conflicts {
        conflicts: merge.conflicts,
        path: self.output.unwrap_or(self.ours),
      }
    );

    let clean = language.parse(&ours).errors.is_empty()
      && language.parse(&theirs).errors.is_empty();

    ensure!(
      !clean || language.parse(&merge.text).errors.is_empty(),
      error::Parse {
        path: self.output.unwrap_or(self.ours),
      }
    );

    Ok(())
  }
}
