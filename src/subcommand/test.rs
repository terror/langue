use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Test {
  #[arg(long)]
  bless: bool,
  grammar: PathBuf,
  #[arg(required = true, value_name = "FIXTURES")]
  paths: Vec<PathBuf>,
}

impl Test {
  fn bless(path: &Path, text: &str, language: &Language) -> Result<Fixture> {
    let blessed = Self::fixture(path, text)?.bless(language);

    if blessed != text {
      fs::write(path, &blessed).context(error::Write { path })?;
    }

    Self::fixture(path, &blessed)
  }

  fn fixture(path: &Path, text: &str) -> Result<Fixture> {
    match text.parse::<Fixture>() {
      Ok(fixture) => Ok(fixture),
      Err(diagnostics) => {
        report(path, text, &diagnostics)?;
        error::Fixture { path }.fail()
      }
    }
  }

  pub(crate) fn run(self) -> Result {
    let language = grammar(&self.grammar, str::parse::<Language>)?;

    let mut cases = 0_usize;

    let mut failed = 0_usize;

    for path in &self.paths {
      let text = fs::read_to_string(path).context(error::Input { path })?;

      let fixture = if self.bless {
        Self::bless(path, &text, &language)?
      } else {
        Self::fixture(path, &text)?
      };

      for case in fixture.cases {
        cases += 1;

        let failures = case.run(&language);

        if !failures.is_empty() {
          failed += 1;
        }

        for failure in failures {
          eprintln!(
            "error: case `{}` in `{}`: {failure}",
            case.name,
            path.display(),
          );
        }
      }
    }

    ensure!(failed == 0, error::Failed { cases, failed });

    Ok(())
  }
}
