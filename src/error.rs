use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub(crate) enum Error {
  #[snafu(display("failed to resolve `{}`", path.display()))]
  Absolute {
    backtrace: Option<Backtrace>,
    path: PathBuf,
    source: io::Error,
  },
  #[snafu(display("analysis found errors"))]
  Analysis { backtrace: Option<Backtrace> },
  #[snafu(display("rewriting `{}` captures names", path.display()))]
  Capture {
    backtrace: Option<Backtrace>,
    path: PathBuf,
  },
  #[snafu(display("failed to run `{}`", program.to_string_lossy()))]
  Command {
    backtrace: Option<Backtrace>,
    program: OsString,
    source: io::Error,
  },
  #[snafu(display(
    "{conflicts} merge conflict{} in `{}`",
    if *conflicts == 1 { "" } else { "s" },
    path.display(),
  ))]
  Conflicts {
    backtrace: Option<Backtrace>,
    conflicts: usize,
    path: PathBuf,
  },
  #[snafu(display("`--coverage` requires a grammar argument"))]
  CoverageGrammar { backtrace: Option<Backtrace> },
  #[snafu(display("failed to create directory `{}`", path.display()))]
  Create {
    backtrace: Option<Backtrace>,
    path: PathBuf,
    source: io::Error,
  },
  #[snafu(display("lexer for `{}` is too large to decode", path.display()))]
  Decode {
    backtrace: Option<Backtrace>,
    path: PathBuf,
  },
  #[snafu(display("{failed} of {cases} test cases failed"))]
  Failed {
    backtrace: Option<Backtrace>,
    cases: usize,
    failed: usize,
  },
  #[snafu(display("invalid fixture `{}`", path.display()))]
  Fixture {
    backtrace: Option<Backtrace>,
    path: PathBuf,
  },
  #[snafu(display("fixture `{}` requires a grammar argument", path.display()))]
  FixtureGrammar {
    backtrace: Option<Backtrace>,
    path: PathBuf,
  },
  #[snafu(display("failed to format `{}`", path.display()))]
  Format {
    backtrace: Option<Backtrace>,
    path: PathBuf,
  },
  #[snafu(display("failed to read input `{}`", path.display()))]
  Input {
    backtrace: Option<Backtrace>,
    path: PathBuf,
    source: io::Error,
  },
  #[snafu(display("invalid grammar `{}`", path.display()))]
  Invalid {
    backtrace: Option<Backtrace>,
    path: PathBuf,
  },
  #[snafu(display("MCP server failed"))]
  Mcp {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("invalid messages in `{}`", path.display()))]
  Messages {
    backtrace: Option<Backtrace>,
    path: PathBuf,
  },
  #[snafu(display(
    "invalid project name `{name}`, names must be lowercase letters, digits and underscores, starting with a letter"
  ))]
  Name {
    backtrace: Option<Backtrace>,
    name: String,
  },
  #[snafu(display("`{backend}` generates multiple files, pass `--output`"))]
  Output {
    backtrace: Option<Backtrace>,
    backend: Backend,
  },
  #[snafu(display("failed to parse `{}`", path.display()))]
  Parse {
    backtrace: Option<Backtrace>,
    path: PathBuf,
  },
  #[snafu(display("invalid pattern `{pattern}`"))]
  Pattern {
    backtrace: Option<Backtrace>,
    pattern: String,
  },
  #[snafu(display("failed to print diagnostic"))]
  Print {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("failed to read grammar `{}`", path.display()))]
  Read {
    backtrace: Option<Backtrace>,
    path: PathBuf,
    source: io::Error,
  },
  #[snafu(display("invalid replacement `{replacement}`"))]
  Replacement {
    backtrace: Option<Backtrace>,
    replacement: String,
  },
  #[snafu(display("rewriting `{}` produces syntax errors", path.display()))]
  Rewrite {
    backtrace: Option<Backtrace>,
    path: PathBuf,
  },
  #[snafu(display(
    "rewrite failed in {count} file{}",
    if *count == 1 { "" } else { "s" },
  ))]
  Rewrites {
    backtrace: Option<Backtrace>,
    count: usize,
  },
  #[snafu(display("failed to start async runtime"))]
  Runtime {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("failed to generate a valid sample from `{}`", path.display()))]
  Sample {
    backtrace: Option<Backtrace>,
    path: PathBuf,
  },
  #[snafu(display("failed to run language server"))]
  Serve {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("failed to read standard input"))]
  Stdin {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("failed to write to standard output"))]
  Stdout {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("path `{}` is not valid unicode", path.display()))]
  Unicode {
    backtrace: Option<Backtrace>,
    path: PathBuf,
  },
  #[snafu(display("`{}` is not interesting", path.display()))]
  Uninteresting {
    backtrace: Option<Backtrace>,
    path: PathBuf,
  },
  #[snafu(display("no matches for `{pattern}`"))]
  Unmatched {
    backtrace: Option<Backtrace>,
    pattern: String,
  },
  #[snafu(display("`{}` needs a {bump} version bump", path.display()))]
  Version {
    backtrace: Option<Backtrace>,
    bump: Bump,
    path: PathBuf,
  },
  #[snafu(display("failed to write `{}`", path.display()))]
  Write {
    backtrace: Option<Backtrace>,
    path: PathBuf,
    source: io::Error,
  },
}
