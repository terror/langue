use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Reduce {
  #[arg(index = 3, last = true, required = true)]
  command: Vec<OsString>,
  #[arg(long)]
  generalize: bool,
  #[arg(index = 1)]
  grammar: PathBuf,
  #[arg(index = 2)]
  input: PathBuf,
}

impl Reduce {
  fn interesting(&self, text: &str) -> Result<bool> {
    let program = &self.command[0];

    let mut child = Command::new(program)
      .args(&self.command[1..])
      .stdin(Stdio::piped())
      .stdout(Stdio::null())
      .stderr(Stdio::null())
      .spawn()
      .context(error::Command { program })?;

    if let Some(mut stdin) = child.stdin.take()
      && let Err(source) = stdin.write_all(text.as_bytes())
      && source.kind() != io::ErrorKind::BrokenPipe
    {
      return Err(error::Command { program }.into_error(source));
    }

    let status = child.wait().context(error::Command { program })?;

    Ok(status.success())
  }

  pub(crate) fn run(self) -> Result {
    let language = language(&self.grammar)?;

    let text = input(Some(&self.input))?;

    ensure!(
      self.interesting(&text)?,
      error::Uninteresting { path: &self.input }
    );

    let reducer = Reducer::new(&language);

    let text =
      reducer.try_reduce(&text, |candidate| self.interesting(candidate))?;

    let output = if self.generalize {
      reducer.try_generalize(&text, |candidate| self.interesting(candidate))?
    } else {
      text
    };

    print(output)
  }
}
