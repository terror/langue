use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Test {
  grammar: PathBuf,
  #[arg(required = true, value_name = "FIXTURES")]
  paths: Vec<PathBuf>,
}

impl Test {
  pub(crate) fn run(self) -> Result {
    let language = grammar(&self.grammar, str::parse::<Language>)?;

    let mut cases = 0_usize;

    let mut failed = 0_usize;

    for path in &self.paths {
      let text = fs::read_to_string(path).context(error::Input { path })?;

      let fixture = match text.parse::<Fixture>() {
        Ok(fixture) => fixture,
        Err(diagnostics) => {
          report(path, &text, &diagnostics)?;
          return error::Fixture { path }.fail();
        }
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
