use {
  super::*, check::Check, format::Format, generate::Generate, grep::Grep,
  mcp::Mcp, new::New, package::Package, parse::Parse, reduce::Reduce,
  rewrite::Rewrite, sample::Sample, semver::Semver, serve::Serve, test::Test,
};

mod check;
mod format;
mod generate;
mod grep;
mod lints;
mod mcp;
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
  #[clap(about = "Check a grammar for errors")]
  Check(Check),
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
      Self::Check(check) => check.run(),
      Self::Format(format) => format.run(),
      Self::Generate(generate) => generate.run(),
      Self::Grep(grep) => grep.run(),
      Self::Lints => lints::run(),
      Self::Mcp(mcp) => mcp.run(),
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
  let source = fs::read_to_string(path).context(error::Read { path })?;

  compile(path, &source, f)
}

pub(crate) fn input(path: Option<&Path>) -> Result<String> {
  match path {
    Some(path) => fs::read_to_string(path).context(error::Input { path }),
    None => io::read_to_string(io::stdin()).context(error::Stdin),
  }
}

pub(crate) fn json_diagnostics(
  source: &str,
  diagnostics: &[Diagnostic],
) -> Value {
  let diagnostics = diagnostics
    .iter()
    .map(|diagnostic| {
      let fixes = diagnostic
        .fixes
        .iter()
        .map(|fix| {
          let edits = fix
            .edits
            .iter()
            .map(|edit| {
              json!({
                "range": json_range(source, &edit.range),
                "text": edit.text,
              })
            })
            .collect::<Vec<Value>>();

          json!({ "edits": edits, "title": fix.title })
        })
        .collect::<Vec<Value>>();

      let labels = diagnostic
        .labels
        .iter()
        .map(|label| {
          json!({
            "message": label.message,
            "range": json_range(source, &label.range),
          })
        })
        .collect::<Vec<Value>>();

      let severity = match diagnostic.severity {
        Severity::Error => "error",
        Severity::Warning => "warning",
      };

      json!({
        "code": diagnostic.code,
        "fixes": fixes,
        "help": diagnostic.help,
        "labels": labels,
        "message": diagnostic.message,
        "range": json_range(source, &diagnostic.range),
        "severity": severity,
      })
    })
    .collect::<Vec<Value>>();

  Value::Array(diagnostics)
}

pub(crate) fn json_element(
  language: &Language,
  element: SyntaxElement,
) -> Value {
  let range = Range::<usize>::from(element.text_range());

  let range = json!({ "end": range.end, "start": range.start });

  match element {
    NodeOrToken::Node(node) => {
      let children = node
        .children_with_tokens()
        .map(|child| json_element(language, child))
        .collect::<Vec<Value>>();

      json!({
        "children": children,
        "kind": language.name(node.kind()),
        "range": range,
      })
    }
    NodeOrToken::Token(token) => json!({
      "kind": language.name(token.kind()),
      "range": range,
      "text": token.text(),
    }),
  }
}

fn json_position(source: &str, offset: usize) -> Value {
  let (line, column) = location(source, offset);

  json!({
    "column": column,
    "line": line,
    "offset": offset,
  })
}

fn json_range(source: &str, range: &Range<usize>) -> Value {
  json!({
    "end": json_position(source, range.end),
    "start": json_position(source, range.start),
  })
}

pub(crate) fn location(source: &str, offset: usize) -> (usize, usize) {
  let prefix = &source[..offset];

  let start = prefix.rfind('\n').map_or(0, |newline| newline + 1);

  (
    prefix.matches('\n').count() + 1,
    prefix[start..].chars().count() + 1,
  )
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
  let path = path.display().to_string();

  let mut stderr = io::stderr().lock();

  for diagnostic in diagnostics {
    let span = (path.as_str(), diagnostic.range.clone());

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
        .with_labels(diagnostic.labels.iter().map(|label| {
          Label::new((path.as_str(), label.range.clone()))
            .with_color(Color::Blue)
            .with_message(&label.message)
        }));

    builder.with_helps(&diagnostic.help);

    let mut report = Vec::new();

    builder
      .finish()
      .write((path.as_str(), Source::from(source)), &mut report)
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
