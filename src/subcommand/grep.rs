use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Grep {
  #[arg(index = 1)]
  grammar: PathBuf,
  #[arg(index = 3)]
  inputs: Vec<PathBuf>,
  #[arg(long = "format", value_enum, default_value_t, help = "Output format")]
  output: OutputFormat,
  #[arg(index = 2)]
  pattern: String,
}

impl Grep {
  pub(crate) fn run(self) -> Result {
    let language = grammar(&self.grammar, str::parse::<Language>)?;

    let search = match Search::new(&language, &self.pattern) {
      Ok(search) => search,
      Err(diagnostics) => {
        report(Path::new("<pattern>"), &self.pattern, &diagnostics)?;
        return error::Pattern {
          pattern: self.pattern,
        }
        .fail();
      }
    };

    let inputs = if self.inputs.is_empty() {
      vec![None]
    } else {
      self.inputs.iter().map(Some).collect()
    };

    let mut matches = Matches::default();

    for path in inputs {
      let text = input(path.map(PathBuf::as_path))?;

      let path = path
        .map_or_else(|| "<stdin>".into(), |path| path.display().to_string());

      for found in search.find(&language.parse(&text).syntax()) {
        if let OutputFormat::Human = self.output {
          let position = Position::new(&text, found.range.start);

          print(format!(
            "{path}:{position}: {}\n",
            &text[found.range.clone()]
          ))?;
        }

        matches.push(Some(&path), &text, &found);
      }
    }

    if let OutputFormat::Json = self.output {
      print_json(&matches)?;
    }

    ensure!(
      !matches.is_empty(),
      error::Unmatched {
        pattern: self.pattern
      }
    );

    Ok(())
  }
}
