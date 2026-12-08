use super::*;

pub(crate) enum Region {
  Changed {
    base: Range<usize>,
    ours: Range<usize>,
    theirs: Range<usize>,
  },
  Stable {
    ours: usize,
  },
}
