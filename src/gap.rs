#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Gap {
  Lines(usize),
  None,
  Space,
}

impl Gap {
  pub(crate) fn whitespace(self, newlines: usize) -> Self {
    match (self, newlines) {
      (Self::Lines(lines), newlines) => Self::Lines(lines + newlines),
      (Self::None | Self::Space, 0) => Self::Space,
      (Self::None | Self::Space, newlines) => Self::Lines(newlines),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn whitespace() {
    #[track_caller]
    fn case(gap: Gap, newlines: usize, expected: Gap) {
      assert_eq!(gap.whitespace(newlines), expected);
    }

    case(Gap::None, 0, Gap::Space);
    case(Gap::None, 2, Gap::Lines(2));
    case(Gap::Space, 0, Gap::Space);
    case(Gap::Space, 1, Gap::Lines(1));
    case(Gap::Lines(1), 0, Gap::Lines(1));
    case(Gap::Lines(1), 2, Gap::Lines(3));
  }
}
