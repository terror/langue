use super::*;

#[derive(Debug, PartialEq)]
pub struct DfaTable {
  pub accepts: Vec<Option<SyntaxKind>>,
  pub classes: Vec<u8>,
  pub ends: Vec<Option<SyntaxKind>>,
  pub transitions: Vec<Vec<usize>>,
}

impl DfaTable {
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
}

#[cfg(test)]
mod tests {
  use super::*;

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
