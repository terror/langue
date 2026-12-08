use {
  super::*, analyze::Analyze, check::Check, decode::Decode, diff::Diff,
  errors::Errors, format::Format, generate::Generate, grep::Grep, mcp::Mcp,
  merge::Merge, new::New, package::Package, parse::Parse, reduce::Reduce,
  rewrite::Rewrite, sample::Sample, semver::Semver, serve::Serve, test::Test,
};

mod analyze;
mod check;
mod decode;
mod diff;
mod errors;
mod format;
mod generate;
mod grep;
mod lints;
mod mcp;
mod merge;
mod new;
mod package;
mod parse;
mod reduce;
mod rewrite;
mod sample;
mod semver;
mod serve;
mod test;

#[derive(Debug, Parser)]
pub(crate) enum Subcommand {
  #[clap(about = "Analyze files written in the language")]
  Analyze(Analyze),
  #[clap(about = "Check a grammar for errors")]
  Check(Check),
  #[clap(about = "Check whether input can be extended to a valid program")]
  Decode(Decode),
  #[clap(about = "List syntax changes between two files, ignoring trivia")]
  Diff(Diff),
  #[clap(about = "List the parser's error states with example inputs")]
  Errors(Errors),
  #[clap(about = "Format a file")]
  Format(Format),
  #[clap(about = "Generate code from a grammar")]
  Generate(Generate),
  #[clap(about = "Search files for a pattern written in the language")]
  Grep(Grep),
  #[clap(about = "List lints and their severities")]
  Lints,
  #[clap(about = "Run a Model Context Protocol server for a grammar")]
  Mcp(Mcp),
  #[clap(about = "Merge two versions of a file structurally")]
  Merge(Merge),
  #[clap(about = "Create a new language project")]
  New(New),
  #[clap(about = "Package an editor extension for a grammar")]
  Package(Package),
  #[clap(about = "Parse a file and print its syntax tree")]
  Parse(Parse),
  #[clap(about = "Shrink a file while a command still accepts it")]
  Reduce(Reduce),
  #[clap(about = "Replace matches of a pattern written in the language")]
  Rewrite(Rewrite),
  #[clap(about = "Generate random programs from a grammar")]
  Sample(Sample),
  #[clap(about = "Suggest a version bump for a grammar change")]
  Semver(Semver),
  #[clap(about = "Run a language server for a grammar")]
  Serve(Serve),
  #[clap(about = "Run test fixtures against a grammar")]
  Test(Test),
}

impl Subcommand {
  pub(crate) fn run(self) -> Result {
    match self {
      Self::Analyze(analyze) => analyze.run(),
      Self::Check(check) => check.run(),
      Self::Decode(decode) => decode.run(),
      Self::Diff(diff) => diff.run(),
      Self::Errors(errors) => errors.run(),
      Self::Format(format) => format.run(),
      Self::Generate(generate) => generate.run(),
      Self::Grep(grep) => grep.run(),
      Self::Lints => lints::run(),
      Self::Mcp(mcp) => mcp.run(),
      Self::Merge(merge) => merge.run(),
      Self::New(new) => new.run(),
      Self::Package(package) => package.run(),
      Self::Parse(parse) => parse.run(),
      Self::Reduce(reduce) => reduce.run(),
      Self::Rewrite(rewrite) => rewrite.run(),
      Self::Sample(sample) => sample.run(),
      Self::Semver(semver) => semver.run(),
      Self::Serve(serve) => serve.run(),
      Self::Test(test) => test.run(),
    }
  }
}

pub(crate) fn compile<T>(
  path: &Path,
  source: &str,
  f: impl FnOnce(&str) -> Result<T, Vec<Diagnostic>>,
) -> Result<T> {
  match f(source) {
    Ok(value) => Ok(value),
    Err(diagnostics) => {
      report(path, source, &diagnostics)?;
      error::Invalid { path }.fail()
    }
  }
}

pub(crate) fn grammar<T>(
  path: &Path,
  f: impl FnOnce(&str) -> Result<T, Vec<Diagnostic>>,
) -> Result<T> {
  grammar_with_warnings(path, |source| Ok((f(source)?, Vec::new())))
}

pub(crate) fn grammar_with_warnings<T>(
  path: &Path,
  f: impl FnOnce(&str) -> Result<(T, Vec<Diagnostic>), Vec<Diagnostic>>,
) -> Result<T> {
  bundle(path, |bundle| f(bundle.text()))
}

fn bundle<T>(
  path: &Path,
  f: impl FnOnce(&Bundle) -> Result<(T, Vec<Diagnostic>), Vec<Diagnostic>>,
) -> Result<T> {
  let bundle = Bundle::load(path).context(error::Read { path })?;

  let result = if bundle.diagnostics().is_empty() {
    f(&bundle)
  } else {
    Err(bundle.diagnostics().to_vec())
  };

  match result {
    Ok((value, warnings)) => {
      for (path, source, warnings) in bundle.files(warnings) {
        report(path, source, &warnings)?;
      }

      Ok(value)
    }
    Err(diagnostics) => {
      for (path, source, diagnostics) in bundle.files(diagnostics) {
        report(path, source, &diagnostics)?;
      }

      error::Invalid { path }.fail()
    }
  }
}

pub(crate) fn input(path: Option<&Path>) -> Result<String> {
  match path {
    Some(path) => fs::read_to_string(path).context(error::Input { path }),
    None => io::read_to_string(io::stdin()).context(error::Stdin),
  }
}

pub(crate) fn print_json(value: &impl Serialize) -> Result {
  print(format!("{:#}\n", json!(value)))
}

pub(crate) fn language(path: &Path) -> Result<Language> {
  let mut language = bundle(path, |bundle| {
    let mut language = bundle.text().parse::<Language>()?;

    let (languages, _) = bundle.languages();

    for (name, embedded) in languages {
      language.embed(name, embedded);
    }

    Ok((language, Vec::new()))
  })?;

  messages(path, |text| language.messages(text))?;

  Ok(language)
}

pub(crate) fn messages(
  grammar: &Path,
  apply: impl FnOnce(&str) -> Vec<Diagnostic>,
) -> Result {
  let Some((path, text)) = messages_file(grammar)? else {
    return Ok(());
  };

  let diagnostics = apply(&text);

  if diagnostics.is_empty() {
    return Ok(());
  }

  report(&path, &text, &diagnostics)?;

  error::Messages { path }.fail()
}

pub(crate) fn messages_file(
  grammar: &Path,
) -> Result<Option<(PathBuf, String)>> {
  let path = grammar.with_extension("messages");

  match fs::read_to_string(&path) {
    Ok(text) => Ok(Some((path, text))),
    Err(source) if source.kind() == io::ErrorKind::NotFound => Ok(None),
    Err(source) => Err(error::Input { path }.into_error(source)),
  }
}

pub(crate) fn print(output: impl Display) -> Result {
  match write!(io::stdout(), "{output}") {
    Err(source) if source.kind() != io::ErrorKind::BrokenPipe => {
      Err(error::Stdout.into_error(source))
    }
    _ => Ok(()),
  }
}

pub(crate) fn report(
  path: &Path,
  source: &str,
  diagnostics: &[Diagnostic],
) -> Result {
  report_files(path, source, diagnostics, &[])
}

pub(crate) fn report_files(
  path: &Path,
  source: &str,
  diagnostics: &[Diagnostic],
  files: &[(FileId, &Path, &str)],
) -> Result {
  let path = path.display().to_string();

  let files = files
    .iter()
    .map(|(file, path, source)| (*file, path.display().to_string(), *source))
    .collect::<Vec<(FileId, String, &str)>>();

  let mut stderr = io::stderr().lock();

  for diagnostic in diagnostics {
    let span = (path.clone(), diagnostic.range.clone());

    let color = match diagnostic.severity {
      Severity::Error => Color::Red,
      Severity::Warning => Color::Yellow,
    };

    let kind = match diagnostic.code {
      Some(code) => format!("{}[{code}]", diagnostic.severity),
      None => diagnostic.severity.to_string(),
    };

    let mut builder =
      Report::build(ReportKind::Custom(&kind, color), span.clone())
        .with_config(Config::new().with_index_type(IndexType::Byte))
        .with_message(&diagnostic.message)
        .with_label(
          Label::new(span)
            .with_color(color)
            .with_message(&diagnostic.message),
        )
        .with_labels(diagnostic.labels.iter().filter_map(|label| {
          let id = match label.file {
            Some(file) => {
              files.iter().find(|(other, _, _)| *other == file)?.1.clone()
            }
            None => path.clone(),
          };

          Some(
            Label::new((id, label.range.clone()))
              .with_color(Color::Blue)
              .with_message(&label.message),
          )
        }));

    builder.with_helps(
      diagnostic
        .help
        .iter()
        .chain(diagnostic.fixes.iter().map(|fix| &fix.title)),
    );

    let mut report = Vec::new();

    builder
      .finish()
      .write(
        sources(
          iter::once((path.clone(), source)).chain(
            files
              .iter()
              .map(|(_, path, source)| (path.clone(), *source)),
          ),
        ),
        &mut report,
      )
      .context(error::Print)?;

    for line in report.split_inclusive(|byte| *byte == b'\n') {
      stderr
        .write_all(line.trim_ascii_end())
        .context(error::Print)?;
      stderr.write_all(b"\n").context(error::Print)?;
    }
  }

  Ok(())
}

pub(crate) fn search<'a>(
  language: &'a Language,
  pattern: &str,
) -> Result<Search<'a>> {
  match Search::new(language, pattern) {
    Ok(search) => Ok(search),
    Err(diagnostics) => {
      report(Path::new("<pattern>"), pattern, &diagnostics)?;
      error::Pattern { pattern }.fail()
    }
  }
}

pub(crate) fn write(directory: &Path, artifacts: Vec<Artifact>) -> Result {
  for artifact in artifacts {
    let path = directory.join(artifact.path);

    if let Some(parent) = path.parent() {
      fs::create_dir_all(parent).context(error::Write { path: parent })?;
    }

    fs::write(&path, artifact.contents).context(error::Write { path })?;
  }

  Ok(())
}
