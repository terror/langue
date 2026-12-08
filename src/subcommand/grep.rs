use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Grep {
  #[arg(index = 1)]
  grammar: PathBuf,
  #[arg(index = 3)]
  inputs: Vec<PathBuf>,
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

    let mut matched = false;

    for path in inputs {
      let text = input(path.map(PathBuf::as_path))?;

      let path = path
        .map_or_else(|| "<stdin>".into(), |path| path.display().to_string());

      for found in search.find(&language.parse(&text).syntax()) {
        let (line, column) = location(&text, found.range.start);

        print(format!("{path}:{line}:{column}: {}\n", &text[found.range]))?;

        matched = true;
      }
    }

    ensure!(
      matched,
      error::Unmatched {
        pattern: self.pattern
      }
    );

    Ok(())
  }
}
