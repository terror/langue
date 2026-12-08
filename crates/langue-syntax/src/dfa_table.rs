use super::*;

#[derive(Debug, PartialEq)]
pub struct DfaTable {
  pub accepts: Vec<Option<SyntaxKind>>,
  pub classes: Vec<u8>,
  pub ends: Vec<Option<SyntaxKind>>,
  pub matches: Vec<Vec<SyntaxKind>>,
  pub transitions: Vec<Vec<usize>>,
}

impl DfaTable {
  fn alive(&self, kind: SyntaxKind) -> Vec<bool> {
    (0..self.ends.len())
      .map(|state| {
        self
          .reachable(state)
          .into_iter()
          .any(|state| self.matches[state].contains(&kind))
      })
      .collect()
  }

  #[must_use]
  pub fn continuations(&self, kind: SyntaxKind) -> BTreeSet<u8> {
    let alive = self.alive(kind);

    let mut continuations = BTreeSet::new();

    for state in 2..self.ends.len() {
      if !alive[state] {
        continue;
      }

      for byte in 0..=u8::MAX {
        if alive[self.next(state, byte)] {
          continuations.insert(byte);
        }
      }
    }

    continuations
  }

  #[must_use]
  pub fn exclusions(&self, kind: SyntaxKind) -> Vec<(Vec<u8>, Vec<u8>)> {
    let mut groups = Vec::<(Vec<u8>, Vec<u8>)>::new();

    for first in 0..0x80 {
      let ends = self
        .reachable(self.next(1, first))
        .into_iter()
        .filter(|state| self.matches[*state].contains(&kind))
        .collect::<Vec<usize>>();

      let followers = (0..0x80)
        .filter(|&follower| {
          let longer = ends
            .iter()
            .map(|&state| self.next(state, follower))
            .filter(|next| !self.matches[*next].contains(&kind))
            .map(|next| self.ends[next])
            .collect::<Vec<Option<SyntaxKind>>>();

          !longer.is_empty() && longer.iter().all(Option::is_some)
        })
        .collect::<Vec<u8>>();

      if followers.is_empty() {
        continue;
      }

      match groups.iter_mut().find(|(_, other)| *other == followers) {
        Some((firsts, _)) => firsts.push(first),
        None => groups.push((vec![first], followers)),
      }
    }

    groups
  }

  #[must_use]
  pub fn extensions(&self) -> BTreeSet<(SyntaxKind, SyntaxKind)> {
    let mut later = vec![BTreeSet::new(); self.ends.len()];

    let mut changed = true;

    while changed {
      changed = false;

      for (state, row) in self.transitions.iter().enumerate() {
        for &next in row.iter().filter(|next| **next != 0) {
          let kinds = later[next]
            .iter()
            .copied()
            .chain(self.ends[next])
            .collect::<Vec<SyntaxKind>>();

          for kind in kinds {
            changed |= later[state].insert(kind);
          }
        }
      }
    }

    let mut extensions = BTreeSet::new();

    for (end, later) in self.ends.iter().zip(later) {
      let Some(shorter) = *end else {
        continue;
      };

      for longer in later {
        if longer != shorter {
          extensions.insert((shorter, longer));
        }
      }
    }

    extensions
  }

  fn next(&self, state: usize, byte: u8) -> usize {
    self.transitions[state][usize::from(self.classes[usize::from(byte)])]
  }

  #[must_use]
  pub fn overlaps(&self) -> BTreeSet<(SyntaxKind, SyntaxKind)> {
    let mut overlaps = BTreeSet::new();

    for kinds in &self.matches {
      for &a in kinds {
        for &b in kinds {
          if a != b {
            overlaps.insert((a, b));
          }
        }
      }
    }

    overlaps
  }

  fn reachable(&self, start: usize) -> BTreeSet<usize> {
    let mut reachable = BTreeSet::new();

    let mut pending = vec![start];

    while let Some(state) = pending.pop() {
      if state == 0 || !reachable.insert(state) {
        continue;
      }

      pending.extend(&self.transitions[state]);
    }

    reachable
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn continuations() {
    let language =
      "grammar foo; token bar = /a[bc]*/; token baz = /d+/; Qux = bar baz;"
        .parse::<Language>()
        .unwrap();

    assert_eq!(
      language.tables().unwrap()[0]
        .continuations(language.kind("bar").unwrap()),
      BTreeSet::from(*b"bc"),
    );
  }

  #[test]
  fn exclusions() {
    #[track_caller]
    fn case(grammar: &str, expected: &[(&str, &str)]) {
      let language = grammar.parse::<Language>().unwrap();

      let kind = language.kind("bar").unwrap();

      assert_eq!(
        language.tables().unwrap()[0].exclusions(kind),
        expected
          .iter()
          .map(|(firsts, followers)| (
            firsts.as_bytes().to_vec(),
            followers.as_bytes().to_vec()
          ))
          .collect::<Vec<(Vec<u8>, Vec<u8>)>>(),
      );
    }

    case(
      "grammar foo; token bar = /[0-9]+/; token baz = /[a-z]+/; Qux = bar baz;",
      &[],
    );
    case(
      "grammar foo; token bar = /-?[0-9]+/; token baz = /[0-9a-z]+/; Qux = bar baz;",
      &[("0123456789", "abcdefghijklmnopqrstuvwxyz")],
    );
  }

  #[test]
  fn overlaps() {
    let language = "grammar foo; token bar = /[0-9]+/; token baz = /[0-9a-z]+/; Qux = bar baz;"
      .parse::<Language>()
      .unwrap();

    let bar = language.kind("bar").unwrap();

    let baz = language.kind("baz").unwrap();

    assert_eq!(
      language.tables().unwrap()[0].overlaps(),
      BTreeSet::from([(bar, baz), (baz, bar)]),
    );
  }

  #[test]
  fn extensions() {
    #[track_caller]
    fn case(grammar: &str, expected: &[(&str, &str)]) {
      let language = grammar.parse::<Language>().unwrap();

      assert_eq!(
        language
          .tables()
          .unwrap()
          .iter()
          .flat_map(DfaTable::extensions)
          .map(|(shorter, longer)| (
            language.name(shorter),
            language.name(longer)
          ))
          .collect::<Vec<(&str, &str)>>(),
        expected,
      );
    }

    case(
      "grammar foo; token bar = /a/; token baz = /b/; Qux = bar baz;",
      &[],
    );
    case(
      "grammar foo; token bar = /[0-9]+/; token baz = /[0-9a-z]+/; Qux = bar baz;",
      &[("bar", "baz")],
    );
    case("grammar foo; Bar = '=' '==';", &[("'='", "'=='")]);
  }
}
