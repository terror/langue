use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Test {
  #[arg(long)]
  bless: bool,
  #[arg(long, help = "Report grammar branches that no test case exercises")]
  coverage: bool,
  grammar: PathBuf,
  #[arg(long = "format", value_enum, default_value_t, help = "Output format")]
  output: OutputFormat,
  #[arg(required = true, value_name = "FIXTURES")]
  paths: Vec<PathBuf>,
}

impl Test {
  fn coverage_human(&self, source: &str, uncovered: &[&Point]) -> String {
    uncovered
      .iter()
      .map(|point| {
        format!(
          "{}:{}: uncovered {} in `{}`: `{}`\n",
          self.grammar.display(),
          Position::new(source, point.range.start),
          point.kind,
          point.rule,
          point.text(source),
        )
      })
      .collect::<Vec<String>>()
      .concat()
  }

  fn fixture(
    &self,
    path: &Path,
    text: &str,
    language: &Language,
    coverage: &mut Coverage,
  ) -> Result<Vec<(String, Vec<Failure>)>> {
    let fixture = Self::parse::<Fixture>(path, text)?;

    let fixture = if self.bless {
      let blessed = fixture.bless(language);
      Self::write(path, text, &blessed)?;
      Self::parse::<Fixture>(path, &blessed)?
    } else {
      fixture
    };

    if self.coverage {
      for case in &fixture.cases {
        coverage.record(language, &case.source);
      }
    }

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
    language: &Language,
    default: &str,
    coverage: &mut Coverage,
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

    if self.coverage && markdown.grammar.is_none() {
      for case in markdown.default_cases(&default) {
        coverage.record(language, &case.source);
      }
    }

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

    let mut coverage = Coverage::new(&language);

    let mut results = Vec::new();

    for path in &self.paths {
      let text = fs::read_to_string(path).context(error::Input { path })?;

      let outcomes =
        if path.extension().is_some_and(|extension| extension == "md") {
          self.markdown(path, &text, &language, &source, &mut coverage)?
        } else {
          self.fixture(path, &text, &language, &mut coverage)?
        };

      for (name, failures) in outcomes {
        results.push((path.as_path(), name, failures));
      }
    }

    let cases = results.len();

    let failed = results
      .iter()
      .filter(|(_, _, failures)| !failures.is_empty())
      .count();

    let mut uncovered = coverage.uncovered(&language).collect::<Vec<&Point>>();

    uncovered.sort_by_key(|point| point.range.start);

    match self.output {
      OutputFormat::Human => {
        for (path, name, failures) in &results {
          for failure in failures {
            eprintln!(
              "error: case `{name}` in `{}`: {failure}",
              path.display()
            );
          }
        }

        if self.coverage {
          print(format!(
            "{} of {} grammar branches covered\n{}",
            coverage.covered(),
            coverage.total(),
            self.coverage_human(&source, &uncovered),
          ))?;
        }
      }
      OutputFormat::Json => {
        let coverage = self
          .coverage
          .then(|| json::Coverage::new(&source, &coverage, &uncovered));

        print_json(&json::TestReport::new(&results, coverage))?;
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
