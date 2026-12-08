use {
  self::{arguments::Arguments, subcommand::Subcommand},
  ariadne::{Color, Config, IndexType, Label, Report, ReportKind, Source},
  clap::{Parser, builder::styling},
  langue::{
    Artifact, Backend, Checker, Diagnostic, Editor, Fixture, Language,
    McpServer, Sampler, Server, Severity,
  },
  snafu::{ErrorCompat, IntoError, ResultExt, Snafu, ensure},
  std::{
    backtrace::{Backtrace, BacktraceStatus},
    ffi::OsString,
    fmt::Display,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::ExitCode,
  },
};

mod arguments;
mod error;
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
