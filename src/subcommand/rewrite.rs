use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Rewrite {
  #[arg(index = 1)]
  grammar: PathBuf,
  #[arg(index = 4)]
  input: Option<PathBuf>,
  #[arg(index = 2)]
  pattern: String,
  #[arg(index = 3)]
  replacement: String,
}

impl Rewrite {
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

    let text = input(self.input.as_deref())?;

    let path = self.input.unwrap_or_else(|| PathBuf::from("<stdin>"));

    let output = match search.rewrite(&text, &self.replacement) {
      Ok(output) => output,
      Err(diagnostics) => {
        report(Path::new("<replacement>"), &self.replacement, &diagnostics)?;
        return error::Replacement {
          replacement: self.replacement,
        }
        .fail();
      }
    };

    let errors = language.parse(&output).errors;

    if language.parse(&text).errors.is_empty() && !errors.is_empty() {
      report(&path, &output, &errors)?;
      return error::Rewrite { path }.fail();
    }

    print(output)
  }
}
