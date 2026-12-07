use super::*;

pub(crate) struct List<T: Display> {
  conjunction: &'static str,
  values: Vec<T>,
}

impl<T: Display> List<T> {
  pub(crate) fn or(values: impl IntoIterator<Item = T>) -> Self {
    Self {
      conjunction: "or",
      values: values.into_iter().collect(),
    }
  }
}

impl<T: Display> Display for List<T> {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    match self.values.as_slice() {
      [] => Ok(()),
      [value] => write!(f, "{value}"),
      [first, second] => write!(f, "{first} {} {second}", self.conjunction),
      [rest @ .., last] => {
        for value in rest {
          write!(f, "{value}, ")?;
        }

        write!(f, "{} {last}", self.conjunction)
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn or() {
    #[track_caller]
    fn case(values: &[&str], expected: &str) {
      assert_eq!(List::or(values).to_string(), expected);
    }

    case(&[], "");
    case(&["foo"], "foo");
    case(&["foo", "bar"], "foo or bar");
    case(&["foo", "bar", "baz"], "foo, bar, or baz");
  }
}
