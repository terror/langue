use super::*;

fn deleted(changes: &[Change], range: &Range<usize>) -> bool {
  changes.iter().any(|change| match change {
    Change::Delete { old, .. } => {
      old.start <= range.start && range.end <= old.end
    }
    _ => false,
  })
}

#[must_use]
pub fn diff(language: &Language, old: &str, new: &str) -> Vec<Change> {
  let old_parse = language.parse(old);

  let new_parse = language.parse(new);

  let changes =
    Differ::new(language).diff(&old_parse.syntax(), &new_parse.syntax());

  let before = Index::new(language, &old_parse);

  let after = Index::new(language, &new_parse);

  let updates = changes
    .iter()
    .enumerate()
    .filter_map(|(index, change)| match change {
      Change::Update { new, old, .. } => {
        Some((old.start, (index, new.clone())))
      }
      _ => None,
    })
    .collect::<FxHashMap<usize, (usize, Range<usize>)>>();

  let mut consumed = FxHashSet::default();

  let mut renames = FxHashMap::default();

  for definition in 0..before.definitions.len() {
    let Some((indices, rename)) =
      rename(new, &before, &after, &updates, &changes, definition)
    else {
      continue;
    };

    renames.insert(indices[0], rename);

    consumed.extend(indices);
  }

  changes
    .into_iter()
    .enumerate()
    .filter_map(|(index, change)| {
      if let Some(rename) = renames.remove(&index) {
        return Some(rename);
      }

      (!consumed.contains(&index)).then_some(change)
    })
    .collect()
}

fn rename(
  new: &str,
  before: &Index,
  after: &Index,
  updates: &FxHashMap<usize, (usize, Range<usize>)>,
  changes: &[Change],
  definition: usize,
) -> Option<(Vec<usize>, Change)> {
  let old = &before.definitions[definition].range;

  let (index, range) = updates.get(&old.start)?;

  let name = &new[range.clone()];

  let target = after
    .definitions
    .iter()
    .position(|definition| definition.range == *range)?;

  let mut indices = vec![*index];

  for reference in before
    .references
    .iter()
    .filter(|reference| reference.resolved == Some(definition))
  {
    if deleted(changes, &reference.range) {
      continue;
    }

    let (index, range) = updates.get(&reference.range.start)?;

    let resolved = after
      .reference_starting_at(range.start)
      .and_then(|reference| after.references[reference].resolved);

    if &new[range.clone()] != name || resolved != Some(target) {
      return None;
    }

    indices.push(*index);
  }

  Some((
    indices.clone(),
    Change::Rename {
      kind: changes[*index].kind(),
      new: range.clone(),
      old: old.clone(),
      references: indices.len() - 1,
    },
  ))
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn renames() {
    #[track_caller]
    fn case(old: &str, new: &str, expected: &[&str]) {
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
        diff(&language, old, new)
          .into_iter()
          .map(|change| match change {
            Change::Rename {
              kind,
              new,
              old,
              references,
            } => format!(
              "rename {} {old:?} {new:?} {references}",
              language.name(kind)
            ),
            change => format!(
              "{} {:?} {:?}",
              language.name(change.kind()),
              change.old_range(),
              change.new_range(),
            ),
          })
          .collect::<Vec<String>>(),
        expected,
      );
    }

    case(
      "let a use a use a",
      "let b use b use b",
      &["rename baz 4..5 4..5 2"],
    );
    case(
      "let a use a let c use a",
      "let b use b let c use c",
      &[
        "baz Some(4..5) Some(4..5)",
        "baz Some(10..11) Some(10..11)",
        "baz Some(22..23) Some(22..23)",
      ],
    );
    case(
      "let a use a use a",
      "let b use b",
      &["rename baz 4..5 4..5 1", "Corge Some(12..17) None"],
    );
  }
}
