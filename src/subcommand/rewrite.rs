use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Rewrite {
  #[arg(index = 1)]
  grammar: PathBuf,
  #[arg(index = 4)]
  inputs: Vec<PathBuf>,
  #[arg(index = 2)]
  pattern: String,
  #[arg(index = 3)]
  replacement: String,
}

impl Rewrite {
  fn project(&self, language: &Language, search: &Search) -> Result {
    let mut workspace = Workspace::new(language);

    for path in &self.inputs {
      let text = fs::read_to_string(path).context(error::Input { path })?;
      workspace.insert(language, path, text);
    }

    match workspace.rewrite(language, search, &self.replacement) {
      Ok(files) => {
        for (path, text) in files {
          fs::write(&path, text).context(error::Write { path: &path })?;
        }

        Ok(())
      }
      Err(ProjectRewriteError::Replacement(diagnostics)) => {
        self.replacement(&diagnostics)
      }
      Err(ProjectRewriteError::Files(files)) => {
        for (path, text, diagnostics) in &files {
          report(path, text, diagnostics)?;
        }

        error::Rewrites { count: files.len() }.fail()
      }
    }
  }

  fn replacement(&self, diagnostics: &[Diagnostic]) -> Result {
    report(Path::new("<replacement>"), &self.replacement, diagnostics)?;
    error::Replacement {
      replacement: self.replacement.clone(),
    }
    .fail()
  }

  pub(crate) fn run(self) -> Result {
    let language = language(&self.grammar)?;

    let search = search(&language, &self.pattern)?;

    if self.inputs.len() > 1 {
      return self.project(&language, &search);
    }

    let path = self.inputs.first();

    let text = input(path.map(PathBuf::as_path))?;

    let path = path.cloned().unwrap_or_else(|| PathBuf::from("<stdin>"));

    match search.rewrite(&text, &self.replacement) {
      Ok(rewrite) => match hygiene(&language, &text, rewrite) {
        Ok(rewrite) => print(rewrite.output),
        Err(diagnostics) => {
          report(&path, &text, &diagnostics)?;
          error::Capture { path }.fail()
        }
      },
      Err(RewriteError::Replacement(diagnostics)) => {
        self.replacement(&diagnostics)
      }
      Err(RewriteError::Syntax { errors, output }) => {
        report(&path, &output, &errors)?;
        error::Rewrite { path }.fail()
      }
    }
  }
}
