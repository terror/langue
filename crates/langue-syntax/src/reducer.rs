use super::*;

pub struct Reducer<'a> {
  language: &'a Language,
  rules: HashMap<SyntaxKind, usize>,
}

impl<'a> Reducer<'a> {
  fn apply(
    text: &str,
    (range, replacement): &(Range<usize>, String),
  ) -> String {
    format!(
      "{}{replacement}{}",
      &text[..range.start],
      &text[range.end..]
    )
  }

  fn compatible(&self, a: &SyntaxNode, b: &SyntaxNode) -> bool {
    match (self.rules.get(&a.kind()), self.rules.get(&b.kind())) {
      (Some(a), Some(b)) => a == b,
      _ => a.kind() == b.kind(),
    }
  }

  fn deletion(
    &self,
    first: &SyntaxElement,
    last: &SyntaxElement,
  ) -> Range<usize> {
    let start = usize::from(first.text_range().start());

    let end = usize::from(last.text_range().end());

    let following = self.whitespace(
      match last {
        NodeOrToken::Node(node) => node.last_token(),
        NodeOrToken::Token(token) => Some(token.clone()),
      },
      SyntaxToken::next_token,
    );

    if following > 0 {
      return start..end + following;
    }

    let preceding = self.whitespace(
      match first {
        NodeOrToken::Node(node) => node.first_token(),
        NodeOrToken::Token(token) => Some(token.clone()),
      },
      SyntaxToken::prev_token,
    );

    start - preceding..end
  }

  fn edits(&self, root: &SyntaxNode) -> Vec<(Range<usize>, String)> {
    let mut edits = Vec::new();

    for element in root.descendants_with_tokens().skip(1) {
      if self.language.trivia(element.kind()) {
        edits.push((Range::<usize>::from(element.text_range()), String::new()));
        continue;
      }

      edits.push((self.deletion(&element, &element), String::new()));

      let NodeOrToken::Node(node) = element else {
        continue;
      };

      let children = node
        .children_with_tokens()
        .filter(|child| !self.language.trivia(child.kind()))
        .collect::<Vec<SyntaxElement>>();

      for pair in children.windows(2) {
        edits.push((self.deletion(&pair[0], &pair[1]), String::new()));
      }

      for descendant in node.descendants().skip(1) {
        if self.compatible(&node, &descendant) {
          edits.push((
            Range::<usize>::from(node.text_range()),
            descendant.text().to_string(),
          ));
        }
      }
    }

    edits.sort_by_key(|(range, replacement)| {
      (
        Reverse(range.len().saturating_sub(replacement.len())),
        range.start,
        range.end,
        replacement.clone(),
      )
    });

    edits.dedup();

    edits
  }

  #[must_use]
  pub fn new(language: &'a Language) -> Self {
    let mut rules = HashMap::new();

    for (index, production) in language.productions.iter().enumerate() {
      let kinds = production
        .kind
        .into_iter()
        .chain(production.branches.iter().filter_map(|(kind, _)| *kind))
        .chain(production.operators.iter().map(|operator| operator.kind))
        .chain(production.prefix.iter().map(|operator| operator.kind));

      for kind in kinds {
        rules.entry(kind).or_insert(index);
      }
    }

    Self { language, rules }
  }

  pub fn reduce(
    &self,
    text: &str,
    mut interesting: impl FnMut(&str) -> bool,
  ) -> String {
    let mut text = text.to_owned();

    while let Some(candidate) = self.step(&text, &mut interesting) {
      text = candidate;
    }

    text
  }

  fn step(
    &self,
    text: &str,
    interesting: &mut impl FnMut(&str) -> bool,
  ) -> Option<String> {
    let parse = self.language.parse(text);

    let valid = parse.errors.is_empty();

    self
      .edits(&parse.syntax())
      .iter()
      .map(|edit| Self::apply(text, edit))
      .filter(|candidate| candidate.len() < text.len())
      .find(|candidate| {
        (!valid || self.language.parse(candidate).errors.is_empty())
          && interesting(candidate)
      })
  }

  fn whitespace(
    &self,
    token: Option<SyntaxToken>,
    step: fn(&SyntaxToken) -> Option<SyntaxToken>,
  ) -> usize {
    let mut length = 0;

    let mut next = token.and_then(|token| step(&token));

    while let Some(token) = next
      && self.language.trivia(token.kind())
      && token.text().trim().is_empty()
    {
      length += token.text().len();
      next = step(&token);
    }

    length
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn reduce() {
    #[track_caller]
    fn case(text: &str, needle: &str, expected: &str) {
      let language = "
        grammar foo;
        token bar = /[0-9]+/;
        trivia space = / +/;
        Baz = | Qux: '[' (Baz (',' Baz)*)? ']' | Quux: bar;
      "
      .parse::<Language>()
      .unwrap();

      assert_eq!(
        Reducer::new(&language).reduce(text, |text| text.contains(needle)),
        expected,
      );
    }

    case("[1, [2, 3], 4]", "3", "3");
    case("[1, 2, 3]", "2,", "[2,3]");
    case("[1, 2", "2", "2");
    case("[1, 2]", "1", "1");
  }
}
