use super::*;

fn propagate(
  language: &Language,
  text: &str,
  renames: &[(String, String)],
) -> String {
  let index = Index::new(language, &language.parse(text));

  let mut edits = index
    .references
    .iter()
    .filter(|reference| reference.resolved.is_none())
    .filter_map(|reference| {
      let (_, new) = renames.iter().find(|(old, new)| {
        *old == reference.name
          && index
            .definitions
            .iter()
            .any(|definition| definition.name == *new)
      })?;

      Some((reference.range.clone(), new.as_str()))
    })
    .collect::<Vec<(Range<usize>, &str)>>();

  edits.sort_by_key(|(range, _)| Reverse(range.start));

  let mut text = text.to_owned();

  for (range, name) in edits {
    text.replace_range(range, name);
  }

  text
}

#[must_use]
pub fn merge(
  language: &Language,
  base: &str,
  ours: &str,
  theirs: &str,
) -> Merge {
  let merge = Merger::new(language).merge(base, ours, theirs);

  if merge.conflicts > 0 {
    return merge;
  }

  let renames = renames(language, base, ours)
    .into_iter()
    .chain(renames(language, base, theirs))
    .collect::<Vec<(String, String)>>();

  if renames.is_empty() {
    return merge;
  }

  let text = propagate(language, &merge.text, &renames);

  let before = Index::new(language, &language.parse(&merge.text));

  let after = Index::new(language, &language.parse(&text));

  let unresolved = |index: &Index| {
    index
      .references
      .iter()
      .filter(|reference| reference.resolved.is_none())
      .count()
  };

  if unresolved(&after) >= unresolved(&before) {
    return merge;
  }

  Merge { text, ..merge }
}

fn renames(
  language: &Language,
  base: &str,
  other: &str,
) -> Vec<(String, String)> {
  diff(language, base, other)
    .into_iter()
    .filter_map(|change| match change {
      Change::Rename { new, old, .. } => {
        Some((base[old].to_owned(), other[new].to_owned()))
      }
      _ => None,
    })
    .collect()
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn propagation() {
    #[track_caller]
    fn case(base: &str, ours: &str, theirs: &str, expected: &str) {
      let language = "
        grammar foo;
        kind bar: sequential;
        token baz = /[a-z]+/;
        trivia space = /\\s+/;
        Qux = (Quux | Corge)*;
        Quux = 'let' baz @def(bar);
        Corge = 'use' baz @ref(bar);
      "
      .parse::<Language>()
      .unwrap();

      assert_eq!(
        merge(&language, base, ours, theirs),
        Merge {
          conflicts: 0,
          text: expected.into(),
        },
      );
    }

    case(
      "let a\nuse a\n",
      "let b\nuse b\n",
      "let a\nuse a\nuse a\n",
      "let b\nuse b\nuse b\n",
    );
    case(
      "let a\nuse a\n",
      "let a\nuse a\nuse a\n",
      "let b\nuse b\n",
      "let b\nuse b\nuse b\n",
    );
    case(
      "let a\n",
      "let b\n",
      "let a\nlet a\nuse a\n",
      "let b\nlet a\nuse a\n",
    );
  }
}
