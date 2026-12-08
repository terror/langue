use super::*;

#[derive(Clone, Copy, Debug, ValueEnum)]
pub(crate) enum FailOn {
  Major,
  Minor,
}

impl FailOn {
  pub(crate) fn fails(self, bump: Bump) -> bool {
    match (self, bump) {
      (_, Bump::Major) | (Self::Minor, Bump::Minor) => true,
      (Self::Major, Bump::Minor) | (_, Bump::Patch) => false,
    }
  }
}
