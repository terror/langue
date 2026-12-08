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
  fn fixture(
    &self,
    path: &Path,
    text: &str,
    language: &Language,
  ) -> Result<Vec<(String, Vec<Failure>)>> {
    let fixture = Self::parse::<Fixture>(path, text)?;

    let fixture = if self.bless {
      let blessed = fixture.bless(language);
      Self::write(path, text, &blessed)?;
      Self::parse::<Fixture>(path, &blessed)?
    } else {
      fixture
    };

    Ok(
      fixture
        .cases
        .iter()
        .map(|case| (case.name.clone(), case.run(language)))
        .collect(),
    )
  }

  fn markdown(
    &self,
    path: &Path,
    text: &str,
    default: &str,
  ) -> Result<Vec<(String, Vec<Failure>)>> {
    let markdown = Self::parse::<Markdown>(path, text)?;

    let default = match &markdown.grammar {
      Some(grammar) => {
        let grammar = path.parent().unwrap_or(Path::new("")).join(grammar);
        Self::source(&grammar)?.0
      }
      None => default.to_owned(),
    };

    let markdown = if self.bless {
      let blessed = markdown.bless(Some(&default));
      Self::write(path, text, &blessed)?;
      Self::parse::<Markdown>(path, &blessed)?
    } else {
      markdown
    };

    Ok(
      markdown
        .run(Some(&default))
        .into_iter()
        .map(|(case, failures)| (case.name.clone(), failures))
        .collect(),
    )
  }

  fn parse<T: FromStr<Err = Vec<Diagnostic>>>(
    path: &Path,
    text: &str,
  ) -> Result<T> {
    match text.parse::<T>() {
      Ok(value) => Ok(value),
      Err(diagnostics) => {
        report(path, text, &diagnostics)?;
        error::Fixture { path }.fail()
      }
    }
  }

  pub(crate) fn run(self) -> Result {
    let (source, mut language) = Self::source(&self.grammar)?;

    messages(&self.grammar, |text| language.messages(text))?;

    let mut cases = 0_usize;

    let mut failed = 0_usize;

    for path in &self.paths {
      let text = fs::read_to_string(path).context(error::Input { path })?;

      let results =
        if path.extension().is_some_and(|extension| extension == "md") {
          self.markdown(path, &text, &source)?
        } else {
          self.fixture(path, &text, &language)?
        };

      for (name, failures) in results {
        cases += 1;

        if !failures.is_empty() {
          failed += 1;
        }

        for failure in failures {
          eprintln!("error: case `{name}` in `{}`: {failure}", path.display());
        }
      }
    }

    ensure!(failed == 0, error::Failed { cases, failed });

    Ok(())
  }

  fn source(path: &Path) -> Result<(String, Language)> {
    grammar(path, |source| {
      source
        .parse::<Language>()
        .map(|language| (source.to_owned(), language))
    })
  }

  fn write(path: &Path, text: &str, blessed: &str) -> Result {
    if blessed != text {
      fs::write(path, blessed).context(error::Write { path })?;
    }

    Ok(())
  }
}
