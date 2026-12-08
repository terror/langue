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
    let language = grammar(&self.grammar, str::parse::<Language>)?;

    let text = input(Some(&self.input))?;

    ensure!(
      self.interesting(&text)?,
      error::Uninteresting { path: &self.input }
    );

    let mut failure = None;

    let mut interesting = |candidate: &str| {
      self.interesting(candidate).unwrap_or_else(|error| {
        failure.get_or_insert(error);
        false
      })
    };

    let reducer = Reducer::new(&language);

    let text = reducer.reduce(&text, &mut interesting);

    let output = if self.generalize {
      reducer.generalize(&text, &mut interesting)
    } else {
      text
    };

    if let Some(error) = failure {
      return Err(error);
    }

    print(output)
  }
}
