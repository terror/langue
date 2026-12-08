use super::*;

fn captured(
  before: &Index,
  after: &Index,
  rewrite: &Rewrite,
  reference: &Reference,
) -> bool {
  let Some(start) = rewrite.input(reference.range.start) else {
    return false;
  };

  let Some(original) = before.reference_starting_at(start) else {
    return false;
  };

  let expected = match before.references[original].resolved {
    Some(definition) => {
      match rewrite.output(before.definitions[definition].range.start) {
        Some(offset) => Some(offset),
        None => return false,
      }
    }
    None => None,
  };

  let actual = reference
    .resolved
    .map(|definition| after.definitions[definition].range.start);

  expected != actual
}

fn fresh(
  language: &Language,
  index: &Index,
  definition: &DefinitionData,
) -> Option<String> {
  let used = index
    .definitions
    .iter()
    .map(|definition| definition.name.as_str())
    .chain(
      index
        .references
        .iter()
        .map(|reference| reference.name.as_str()),
    )
    .collect::<HashSet<&str>>();

  let name = &definition.name;

  (1..=100)
    .flat_map(|n| {
      [
        format!("{name}{n}"),
        format!("{name}_{n}"),
        format!("{name}{}", "x".repeat(n)),
      ]
    })
    .find(|candidate| {
      !used.contains(candidate.as_str())
        && language.lexes_as(candidate, definition.token)
    })
}

pub fn hygiene(
  language: &Language,
  input: &str,
  mut rewrite: Rewrite,
) -> Result<Rewrite, Vec<Diagnostic>> {
  let before = Index::new(language, &language.parse(input));

  loop {
    let after = Index::new(language, &language.parse(&rewrite.output));

    let captures = after
      .references
      .iter()
      .filter(|reference| captured(&before, &after, &rewrite, reference))
      .collect::<Vec<&Reference>>();

    let Some(capture) = captures.first() else {
      return Ok(rewrite);
    };

    let renamed = capture
      .resolved
      .filter(|definition| {
        rewrite
          .input(after.definitions[*definition].range.start)
          .is_none()
      })
      .and_then(|definition| {
        rename(language, &after, definition, &mut rewrite)
      });

    if renamed.is_none() {
      return Err(
        captures
          .iter()
          .map(|reference| {
            Diagnostic::new(
              format!("rewrite captures `{}`", reference.name),
              reference.range.clone(),
            )
          })
          .collect(),
      );
    }
  }
}

fn rename(
  language: &Language,
  index: &Index,
  definition: usize,
  rewrite: &mut Rewrite,
) -> Option<()> {
  let name = fresh(language, index, &index.definitions[definition])?;

  let mut ranges = index
    .references
    .iter()
    .filter(|reference| {
      reference.resolved == Some(definition)
        && rewrite.input(reference.range.start).is_none()
    })
    .map(|reference| reference.range.clone())
    .chain(iter::once(index.definitions[definition].range.clone()))
    .collect::<Vec<Range<usize>>>();

  ranges.sort_by_key(|range| Reverse(range.start));

  for range in ranges {
    rewrite.replace(range, &name);
  }

  Some(())
}

#[cfg(test)]
mod tests {
  use {super::*, langue_syntax::Search, pretty_assertions::assert_eq};

  #[test]
  fn hygiene() {
    #[track_caller]
    fn case(
      pattern: &str,
      replacement: &str,
      text: &str,
      expected: Result<&str, Vec<Diagnostic>>,
    ) {
      let language = r"
        grammar foo;
        kind bar: sequential;
        token name = /[a-z]+/;
        trivia space = / +/;
        Items = Item*;
        Item = Def | Use | Block;
        Def = 'def' name @def(bar);
        Use = 'use' name @ref(bar);
        Block @scope = '{' Item* '}';
      "
      .parse::<Language>()
      .unwrap();

      let rewrite = Search::new(&language, pattern)
        .unwrap()
        .rewrite(text, replacement)
        .unwrap();

      assert_eq!(
        super::hygiene(&language, text, rewrite).map(|rewrite| rewrite.output),
        expected.map(str::to_owned),
      );
    }

    case(
      "use $x",
      "{ def a use $x }",
      "def b use b",
      Ok("def b { def a use b }"),
    );
    case(
      "use $x",
      "{ def a use a use $x }",
      "def a use a",
      Ok("def a { def ax use ax use a }"),
    );
    case(
      "$$$p use $x { def $y }",
      "$$$p { def $y use $x }",
      "def a use a { def a }",
      Err(vec![Diagnostic::new("rewrite captures `a`", 18..19)]),
    );
  }
}
