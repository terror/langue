use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Test {
  #[arg(long)]
  bless: bool,
  #[arg(long, help = "Report grammar branches that no test case exercises")]
  coverage: bool,
  #[arg(long = "format", value_enum, default_value_t, help = "Output format")]
  output: OutputFormat,
  #[arg(
    required = true,
    value_name = "FILES",
    help = "Grammar followed by test files, the grammar may be omitted when every file is a Markdown suite with its own grammar"
  )]
  paths: Vec<PathBuf>,
}

impl Test {
  fn fixture(
    &self,
    path: &Path,
    text: &str,
    target: &mut Target,
  ) -> Result<Vec<(String, Vec<Failure>)>> {
    let fixture = Self::parse::<Fixture>(path, text)?;

    let fixture = if self.bless {
      let blessed = fixture.bless(&target.language);
      Self::write(path, text, &blessed)?;
      Self::parse::<Fixture>(path, &blessed)?
    } else {
      fixture
    };

    if self.coverage {
      for case in &fixture.cases {
        target.coverage.record(&target.language, &case.source);
      }
    }

    Ok(
      fixture
        .cases
        .iter()
        .map(|case| (case.name.clone(), case.run(&target.language)))
        .collect(),
    )
  }

  fn markdown(
    &self,
    path: &Path,
    text: &str,
    target: Option<&mut Target>,
  ) -> Result<Vec<(String, Vec<Failure>)>> {
    let markdown = Self::parse::<Markdown>(path, text)?;

    let default = match (&markdown.grammar, &target) {
      (Some(grammar), _) => {
        let grammar = path.parent().unwrap_or(Path::new("")).join(grammar);
        Some(Target::source(&grammar)?.0)
      }
      (None, Some(target)) => Some(target.source.clone()),
      (None, None) => None,
    };

    let markdown = if self.bless {
      let blessed = markdown.bless(default.as_deref());
      Self::write(path, text, &blessed)?;
      Self::parse::<Markdown>(path, &blessed)?
    } else {
      markdown
    };

    if let Some(target) = target
      && self.coverage
      && markdown.grammar.is_none()
    {
      for case in markdown.default_cases(&target.source) {
        target.coverage.record(&target.language, &case.source);
      }
    }

    Ok(
      markdown
        .run(default.as_deref())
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
    let (grammar, files) = match self.paths.split_first() {
      Some((first, rest))
        if first
          .extension()
          .is_some_and(|extension| extension == "langue") =>
      {
        (Some(first), rest)
      }
      _ => (None, self.paths.as_slice()),
    };

    let mut target = grammar.map(|path| Target::new(path)).transpose()?;

    ensure!(!self.coverage || target.is_some(), error::CoverageGrammar);

    let mut results = Vec::new();

    for path in files {
      let text = fs::read_to_string(path).context(error::Input { path })?;

      let outcomes =
        if path.extension().is_some_and(|extension| extension == "md") {
          self.markdown(path, &text, target.as_mut())?
        } else {
          let Some(target) = &mut target else {
            return error::FixtureGrammar { path }.fail();
          };

          self.fixture(path, &text, target)?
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

    let report = target.as_ref().filter(|_| self.coverage);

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

        if let Some(target) = report {
          print(target.human())?;
        }
      }
      OutputFormat::Json => {
        print_json(&json::TestReport::new(&results, report.map(Target::json)))?;
      }
    }

    ensure!(failed == 0, error::Failed { cases, failed });

    Ok(())
  }

  fn write(path: &Path, text: &str, blessed: &str) -> Result {
    if blessed != text {
      fs::write(path, blessed).context(error::Write { path })?;
    }

    Ok(())
  }
}

struct Target {
  coverage: Coverage,
  language: Language,
  path: PathBuf,
  source: String,
}

impl Target {
  fn human(&self) -> String {
    let lines = self
      .uncovered()
      .into_iter()
      .map(|point| {
        format!(
          "{}:{}: uncovered {} in `{}`: `{}`\n",
          self.path.display(),
          Position::new(&self.source, point.range.start),
          point.kind,
          point.rule,
          point.text(&self.source),
        )
      })
      .collect::<Vec<String>>()
      .concat();

    format!(
      "{} of {} grammar branches covered\n{lines}",
      self.coverage.covered(),
      self.coverage.total(),
    )
  }

  fn json(&self) -> json::Coverage {
    json::Coverage::new(&self.source, &self.coverage, &self.uncovered())
  }

  fn new(path: &Path) -> Result<Self> {
    let (source, mut language) = Self::source(path)?;

    messages(path, |text| language.messages(text))?;

    Ok(Self {
      coverage: Coverage::new(&language),
      language,
      path: path.into(),
      source,
    })
  }

  fn source(path: &Path) -> Result<(String, Language)> {
    grammar(path, |source| {
      source
        .parse::<Language>()
        .map(|language| (source.to_owned(), language))
    })
  }

  fn uncovered(&self) -> Vec<&Point> {
    let mut uncovered = self
      .coverage
      .uncovered(&self.language)
      .collect::<Vec<&Point>>();

    uncovered.sort_by_key(|point| point.range.start);

    uncovered
  }
}
