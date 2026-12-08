use super::*;

const DEPTH: usize = 8;

#[derive(Debug, PartialEq)]
pub struct Comparison {
  pub added: Option<String>,
  pub changed: Option<String>,
  pub removed: Option<String>,
}

impl Comparison {
  fn accepts(language: &Language, text: &str) -> bool {
    language.parse(text).errors.is_empty()
  }

  #[must_use]
  pub fn bump(&self) -> Bump {
    if self.removed.is_some() || self.changed.is_some() {
      Bump::Major
    } else if self.added.is_some() {
      Bump::Minor
    } else {
      Bump::Patch
    }
  }

  fn changed(old: &Language, new: &Language, text: &str) -> bool {
    Self::accepts(old, text)
      && Self::accepts(new, text)
      && Self::shape(old, text) != Self::shape(new, text)
  }

  fn missing(
    from: &Language,
    to: &Language,
    samples: &[String],
  ) -> Option<String> {
    let sample = samples.iter().find(|sample| !Self::accepts(to, sample))?;

    Some(Reducer::new(from).reduce(sample, |candidate| {
      Self::accepts(from, candidate) && !Self::accepts(to, candidate)
    }))
  }

  #[must_use]
  pub fn new(old: &Language, new: &Language, seed: u64, count: usize) -> Self {
    let olds = Sampler::new(old, seed, DEPTH).samples(count);

    let news = Sampler::new(new, seed, DEPTH).samples(count);

    let changed = olds
      .iter()
      .chain(&news)
      .find(|sample| Self::changed(old, new, sample))
      .map(|sample| {
        Reducer::new(old)
          .reduce(sample, |candidate| Self::changed(old, new, candidate))
      });

    Self {
      added: Self::missing(new, old, &news),
      changed,
      removed: Self::missing(old, new, &olds),
    }
  }

  fn shape(language: &Language, text: &str) -> Vec<String> {
    language
      .parse(text)
      .syntax()
      .descendants_with_tokens()
      .filter(|element| !language.trivia(element.kind()))
      .map(|element| match element {
        NodeOrToken::Node(node) => language.name(node.kind()).to_owned(),
        NodeOrToken::Token(token) => {
          format!("{} {}", language.name(token.kind()), token.text())
        }
      })
      .collect()
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn compare() {
    #[track_caller]
    fn case(old: &str, new: &str, expected: [Option<&str>; 3], bump: Bump) {
      let old = format!("grammar foo; {old}").parse::<Language>().unwrap();

      let new = format!("grammar foo; {new}").parse::<Language>().unwrap();

      let comparison = Comparison::new(&old, &new, 0, 100);

      let [added, changed, removed] =
        expected.map(|text| text.map(str::to_owned));

      assert_eq!(
        comparison,
        Comparison {
          added,
          changed,
          removed,
        },
      );

      assert_eq!(comparison.bump(), bump);
    }

    case(
      "Bar = 'a'*;",
      "Bar = 'a'*;",
      [None, None, None],
      Bump::Patch,
    );
    case(
      "Bar = ('a' | 'b')*;",
      "Bar = 'a'*;",
      [None, None, Some("b")],
      Bump::Major,
    );
    case(
      "Bar = 'a'*;",
      "Bar = ('a' | 'b')*;",
      [Some("b"), None, None],
      Bump::Minor,
    );
    case(
      "Bar = Baz*; Baz = 'a';",
      "Bar = Qux*; Qux = 'a';",
      [None, Some("a"), None],
      Bump::Major,
    );
  }
}
