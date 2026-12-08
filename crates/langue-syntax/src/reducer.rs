use super::*;

const SAMPLES: usize = 10;

pub struct Reducer<'a> {
  language: &'a Language,
  rules: HashMap<SyntaxKind, usize>,
}

impl<'a> Reducer<'a> {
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

  fn edits(&self, root: &SyntaxNode) -> Vec<Edit> {
    let mut edits = Vec::new();

    for element in root.descendants_with_tokens().skip(1) {
      if self.language.trivia(element.kind()) {
        edits.push(Edit {
          range: element.text_range().into(),
          text: String::new(),
        });
        continue;
      }

      edits.push(Edit {
        range: self.deletion(&element, &element),
        text: String::new(),
      });

      let NodeOrToken::Node(node) = element else {
        continue;
      };

      let children = node
        .children_with_tokens()
        .filter(|child| !self.language.trivia(child.kind()))
        .collect::<Vec<SyntaxElement>>();

      for pair in children.windows(2) {
        edits.push(Edit {
          range: self.deletion(&pair[0], &pair[1]),
          text: String::new(),
        });
      }

      for descendant in node.descendants().skip(1) {
        if self.compatible(&node, &descendant) {
          edits.push(Edit {
            range: node.text_range().into(),
            text: descendant.text().to_string(),
          });
        }
      }
    }

    edits.sort_by_key(|edit| {
      (
        Reverse(edit.range.len().saturating_sub(edit.text.len())),
        edit.range.start,
        edit.range.end,
        edit.text.clone(),
      )
    });

    edits.dedup();

    edits
  }

  pub fn generalize(
    &self,
    text: &str,
    mut interesting: impl FnMut(&str) -> bool,
  ) -> String {
    let parse = self.language.parse(text);

    let valid = parse.errors.is_empty();

    let mut sampler = Sampler::new(self.language, 0, 4);

    let mut holes = Vec::new();

    let mut preorder = parse.syntax().preorder();

    while let Some(event) = preorder.next() {
      let WalkEvent::Enter(node) = event else {
        continue;
      };

      let range = Range::<usize>::from(node.text_range());

      if range.len() == text.len() {
        continue;
      }

      let Some(&rule) = self.rules.get(&node.kind()) else {
        continue;
      };

      let candidates = iter::repeat_with(|| sampler.sample_rule(rule))
        .take(SAMPLES)
        .flatten()
        .map(|sample| {
          format!("{}{sample}{}", &text[..range.start], &text[range.end..])
        })
        .filter(|candidate| {
          candidate != text
            && (!valid || self.language.parse(candidate).errors.is_empty())
        })
        .collect::<Vec<String>>();

      if candidates.is_empty()
        || !candidates.iter().all(|candidate| interesting(candidate))
      {
        continue;
      }

      holes.push(range);

      preorder.skip_subtree();
    }

    let mut pattern = String::new();

    let mut position = 0;

    for (index, range) in holes.into_iter().enumerate() {
      pattern.push_str(&text[position..range.start]);
      pattern.push('$');
      pattern.push_str(&Self::name(index));
      position = range.end;
    }

    pattern.push_str(&text[position..]);

    pattern
  }

  fn name(index: usize) -> String {
    let letter = (b'a'..=b'z')
      .map(char::from)
      .cycle()
      .nth(index)
      .unwrap_or('a');

    iter::repeat_n(letter, index / 26 + 1).collect()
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
      .map(|edit| {
        let mut candidate = text.to_owned();
        edit.apply(&mut candidate);
        candidate
      })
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

  #[test]
  fn generalize() {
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
        Reducer::new(&language).generalize(text, |text| text.contains(needle)),
        expected,
      );
    }

    case("[1,2]", "2", "[$a,2]");
  }
}
