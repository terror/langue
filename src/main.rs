use {
  self::{
    arguments::Arguments, fail_on::FailOn, output_format::OutputFormat,
    subcommand::Subcommand,
  },
  ariadne::{Color, Config, IndexType, Label, Report, ReportKind, sources},
  clap::{Parser, ValueEnum, builder::styling},
  langue::{
    Artifact, Backend, Bump, Bundle, Catalogue, Change, Checker, Comparison,
    Coverage, Diagnostic, Editor, Failure, FileId, Fixture, LANGUE_GRAMMAR,
    Language, Lint, Markdown, McpServer, Point, Position, ProjectRewriteError,
    Reducer, RewriteError, Sampler, Search, Server, Severity, Workspace, diff,
    hygiene,
    json::{
      self, Changes, Decoding, Diagnostics, Formatted, Matches, SyntaxTree,
    },
    merge,
  },
  serde::Serialize,
  serde_json::json,
  snafu::{ErrorCompat, IntoError, OptionExt, ResultExt, Snafu, ensure},
  std::{
    backtrace::{Backtrace, BacktraceStatus},
    collections::BTreeSet,
    ffi::OsString,
    fmt::Display,
    fs,
    io::{self, Write},
    iter,
    path::{self, Path, PathBuf},
    process::{Command, ExitCode, Stdio},
    str::FromStr,
  },
  strum::IntoEnumIterator,
};

mod arguments;
mod error;
mod fail_on;
mod output_format;
mod subcommand;

type Result<T = (), E = error::Error> = std::result::Result<T, E>;

fn main() -> ExitCode {
  if let Err(error) = Arguments::parse().run() {
    eprintln!("error: {error}");

    let causes = error.iter_chain().skip(1).collect::<Vec<_>>();

    for (i, cause) in causes.iter().enumerate() {
      eprintln!(
        "       {}─ {cause}",
        if i == causes.len() - 1 { '└' } else { '├' }
      );
    }

    if let Some(backtrace) = ErrorCompat::backtrace(&error)
      && backtrace.status() == BacktraceStatus::Captured
    {
      eprintln!();
      eprintln!("backtrace:");
      eprintln!("{backtrace}");
    }

    return ExitCode::FAILURE;
  }

  ExitCode::SUCCESS
}
