use {super::*, check::Check};

mod check;

#[derive(Debug, Parser)]
pub(crate) enum Subcommand {
  #[clap(about = "Check a grammar for errors")]
  Check(Check),
}

impl Subcommand {
  pub(crate) fn run(self) -> Result {
    match self {
      Self::Check(check) => check.run(),
    }
  }
}
