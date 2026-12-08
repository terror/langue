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

    match search.rewrite(&text, &self.replacement) {
      Ok(rewrite) => match hygiene(&language, &text, rewrite) {
        Ok(rewrite) => print(rewrite.output),
        Err(diagnostics) => {
          report(&path, &text, &diagnostics)?;
          error::Capture { path }.fail()
        }
      },
      Err(RewriteError::Replacement(diagnostics)) => {
        report(Path::new("<replacement>"), &self.replacement, &diagnostics)?;
        error::Replacement {
          replacement: self.replacement,
        }
        .fail()
      }
      Err(RewriteError::Syntax { errors, output }) => {
        report(&path, &output, &errors)?;
        error::Rewrite { path }.fail()
      }
    }
  }
}
