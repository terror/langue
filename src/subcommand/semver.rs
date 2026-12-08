use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Semver {
  #[arg(default_value_t = 100, long)]
  count: usize,
  #[arg(long, value_enum)]
  fail_on: Option<FailOn>,
  #[arg(index = 2)]
  new: PathBuf,
  #[arg(index = 1)]
  old: PathBuf,
  #[arg(default_value_t = 0, long)]
  seed: u64,
}

impl Semver {
  pub(crate) fn run(self) -> Result {
    let old = grammar(&self.old, str::parse::<Language>)?;

    let new = grammar(&self.new, str::parse::<Language>)?;

    let comparison = Comparison::new(&old, &new, self.seed, self.count);

    let witnesses = [
      ("removed", &comparison.removed),
      ("added", &comparison.added),
      ("changed", &comparison.changed),
    ];

    for (label, witness) in witnesses {
      if let Some(witness) = witness {
        print(format!("{label}: {witness}\n"))?;
      }
    }

    let bump = comparison.bump();

    print(format!("{bump}\n"))?;

    if let Some(fail_on) = self.fail_on {
      ensure!(
        !fail_on.fails(bump),
        error::Version {
          bump,
          path: self.new
        }
      );
    }

    Ok(())
  }
}
