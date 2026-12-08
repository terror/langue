use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Sample {
  #[arg(default_value_t = 1, long)]
  count: usize,
  #[arg(default_value_t = 8, long)]
  depth: usize,
  grammar: PathBuf,
  #[arg(long)]
  seed: Option<u64>,
}

impl Sample {
  pub(crate) fn run(self) -> Result {
    let language = grammar(&self.grammar, str::parse::<Language>)?;

    let seed = self.seed.unwrap_or_else(|| fastrand::u64(..));

    let samples = Sampler::new(&language, seed, self.depth).samples(self.count);

    ensure!(
      samples.len() == self.count,
      error::Sample { path: self.grammar }
    );

    for sample in samples {
      print(format!("{sample}\n"))?;
    }

    Ok(())
  }
}
