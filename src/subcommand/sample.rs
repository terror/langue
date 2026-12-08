use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Sample {
  #[arg(default_value_t = 1, long, conflicts_with = "cover")]
  count: usize,
  #[arg(long, help = "Print samples until every grammar branch is covered")]
  cover: bool,
  #[arg(default_value_t = 8, long)]
  depth: usize,
  grammar: PathBuf,
  #[arg(long)]
  seed: Option<u64>,
}

impl Sample {
  pub(crate) fn run(self) -> Result {
    let language = language(&self.grammar)?;

    let seed = self.seed.unwrap_or_else(|| fastrand::u64(..));

    let samples = if self.cover {
      Sampler::new(&language, seed, self.depth).cover().0
    } else {
      Sampler::new(&language, seed, self.depth).samples(self.count)
    };

    ensure!(
      self.cover || samples.len() == self.count,
      error::Sample { path: self.grammar }
    );

    for sample in samples {
      print(format!("{sample}\n"))?;
    }

    Ok(())
  }
}
