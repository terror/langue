use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Analyze {
  grammar: PathBuf,
  #[arg(required = true)]
  inputs: Vec<PathBuf>,
  #[arg(
    long = "format",
    value_enum,
    default_value_t,
    help = "Diagnostic output format"
  )]
  output: OutputFormat,
}

impl Analyze {
  pub(crate) fn run(self) -> Result {
    let language = language(&self.grammar)?;

    let mut workspace = Workspace::new(&language);

    let mut inputs = Vec::new();

    for path in &self.inputs {
      let text = fs::read_to_string(path).context(error::Input { path })?;
      inputs.push(workspace.insert(&language, path, text));
    }

    let mut attempted = BTreeSet::new();

    loop {
      let missing = workspace
        .missing()
        .into_iter()
        .filter(|path| attempted.insert(path.clone()))
        .collect::<Vec<PathBuf>>();

      if missing.is_empty() {
        break;
      }

      for path in missing {
        if let Ok(text) = fs::read_to_string(&path) {
          workspace.insert(&language, &path, text);
        }
      }
    }

    let files = workspace.files();

    let analyzed = inputs
      .into_iter()
      .filter_map(|file| {
        let (_, path, text) =
          files.iter().find(|(other, _, _)| *other == file)?;

        Some((*path, *text, workspace.diagnostics(&language, file)))
      })
      .collect::<Vec<(&Path, &str, Vec<Diagnostic>)>>();

    match self.output {
      OutputFormat::Human => {
        for (path, text, diagnostics) in &analyzed {
          report_files(path, text, diagnostics, &files)?;
        }
      }
      OutputFormat::Json => {
        print_json(&Diagnostics::files(&analyzed, &files))?;
      }
    }

    ensure!(
      !analyzed
        .iter()
        .flat_map(|(_, _, diagnostics)| diagnostics)
        .any(Diagnostic::is_error),
      error::Analysis
    );

    Ok(())
  }
}
