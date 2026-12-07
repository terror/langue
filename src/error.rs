use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub(crate) enum Error {
  #[snafu(display("failed to read grammar `{}`", path.display()))]
  Read {
    backtrace: Option<Backtrace>,
    path: PathBuf,
    source: io::Error,
  },
}
