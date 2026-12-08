use super::*;

const SAMPLES: usize = 10;

pub struct Reducer<'a> {
  language: &'a Language,
  rules: HashMap<SyntaxKind, usize>,
}

impl<'a> Reducer<'a> {
  fn accepts_all<E>(
    candidates: &[String],
    interesting: &mut impl FnMut(&str) -> Result<bool, E>,
  ) -> Result<bool, E> {
    for candidate in candidates {
      if !interesting(candidate)? {
        return Ok(false);
      }
    }

    Ok(true)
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

      let children = self.language.children(&node);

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
    let Ok(pattern) = self.try_generalize(text, |candidate| {
      Ok::<bool, Infallible>(interesting(candidate))
    });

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
    let Ok(text) = self.try_reduce(text, |candidate| {
      Ok::<bool, Infallible>(interesting(candidate))
    });

    text
  }

  fn step<E>(
    &self,
    text: &str,
    interesting: &mut impl FnMut(&str) -> Result<bool, E>,
  ) -> Result<Option<String>, E> {
    let parse = self.language.parse(text);

    let valid = parse.errors.is_empty();

    for edit in self.edits(&parse.syntax()) {
      let mut candidate = text.to_owned();

      edit.apply(&mut candidate);

      if candidate.len() < text.len()
        && (!valid || self.language.valid(&candidate))
        && interesting(&candidate)?
      {
        return Ok(Some(candidate));
      }
    }

    Ok(None)
  }

  pub fn try_generalize<E>(
    &self,
    text: &str,
    mut interesting: impl FnMut(&str) -> Result<bool, E>,
  ) -> Result<String, E> {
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
          candidate != text && (!valid || self.language.valid(candidate))
        })
        .collect::<Vec<String>>();

      if candidates.is_empty()
        || !Self::accepts_all(&candidates, &mut interesting)?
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

    Ok(pattern)
  }

  pub fn try_reduce<E>(
    &self,
    text: &str,
    mut interesting: impl FnMut(&str) -> Result<bool, E>,
  ) -> Result<String, E> {
    let mut text = text.to_owned();

    while let Some(candidate) = self.step(&text, &mut interesting)? {
      text = candidate;
    }

    Ok(text)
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

  #[test]
  fn errors() {
    let language = "
      grammar foo;
      token bar = /[0-9]+/;
      Baz = | Qux: '[' (Baz (',' Baz)*)? ']' | Quux: bar;
    "
    .parse::<Language>()
    .unwrap();

    let reducer = Reducer::new(&language);

    assert_eq!(reducer.try_reduce("[1,2]", |_| Err("foo")), Err("foo"));

    assert_eq!(reducer.try_generalize("[1,2]", |_| Err("foo")), Err("foo"));
  }
}
