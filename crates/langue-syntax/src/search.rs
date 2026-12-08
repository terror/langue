use super::*;

#[derive(Debug, PartialEq)]
pub struct Match {
  pub bindings: BTreeMap<String, Range<usize>>,
  pub range: Range<usize>,
}

pub struct Search<'a> {
  language: &'a Language,
  names: BTreeSet<String>,
  patterns: Vec<SyntaxElement>,
}

impl<'a> Search<'a> {
  fn children(&self, node: &SyntaxNode) -> Vec<SyntaxElement> {
    node
      .children_with_tokens()
      .filter(|child| !self.language.trivia(child.kind()))
      .collect()
  }

  #[must_use]
  pub fn find(&self, root: &SyntaxNode) -> Vec<Match> {
    let mut matches = Vec::new();

    let mut preorder = root.preorder_with_tokens();

    while let Some(event) = preorder.next() {
      let WalkEvent::Enter(element) = event else {
        continue;
      };

      if self.language.trivia(element.kind()) {
        continue;
      }

      let Some(bindings) = self
        .patterns
        .iter()
        .find_map(|pattern| self.unify(pattern, &element))
      else {
        continue;
      };

      matches.push(Match {
        bindings,
        range: element.text_range().into(),
      });

      preorder.skip_subtree();
    }

    matches
  }

  fn green(element: &SyntaxElement) -> NodeOrToken<GreenNode, GreenToken> {
    match element {
      NodeOrToken::Node(node) => NodeOrToken::Node(node.green().to_owned()),
      NodeOrToken::Token(token) => NodeOrToken::Token(token.green().to_owned()),
    }
  }

  fn holes(language: &Language, text: &str) -> Vec<Range<usize>> {
    language
      .holes(text)
      .into_iter()
      .filter(|lexeme| lexeme.kind == SyntaxKind::HOLE)
      .map(|lexeme| lexeme.range)
      .collect()
  }

  fn matches(
    &self,
    pattern: &SyntaxElement,
    target: &SyntaxElement,
    bindings: &mut BTreeMap<String, SyntaxElement>,
  ) -> bool {
    match (pattern, target) {
      (NodeOrToken::Token(hole), _) if hole.kind() == SyntaxKind::HOLE => {
        let name = &hole.text()[1..];

        if name == "_" {
          return true;
        }

        if let Some(bound) = bindings.get(name) {
          return self.tokens(bound) == self.tokens(target);
        }

        bindings.insert(name.into(), target.clone());

        true
      }
      (NodeOrToken::Token(pattern), NodeOrToken::Token(target)) => {
        pattern.kind() == target.kind() && pattern.text() == target.text()
      }
      (NodeOrToken::Node(pattern), NodeOrToken::Node(target)) => {
        let patterns = self.children(pattern);

        let targets = self.children(target);

        pattern.kind() == target.kind()
          && patterns.len() == targets.len()
          && patterns
            .iter()
            .zip(&targets)
            .all(|(pattern, target)| self.matches(pattern, target, bindings))
      }
      _ => false,
    }
  }

  pub fn new(
    language: &'a Language,
    pattern: &str,
  ) -> Result<Self, Vec<Diagnostic>> {
    let mut patterns = Vec::new();

    let mut seen = Vec::new();

    for rule in language
      .entry
      .into_iter()
      .chain(0..language.productions.len())
    {
      let parse = language.parse_holes(pattern, rule);

      if !parse.errors.is_empty() {
        continue;
      }

      let Some(element) = Self::strip(language, parse.syntax()) else {
        continue;
      };

      let green = Self::green(&element);

      if !seen.contains(&green) {
        seen.push(green);
        patterns.push(element);
      }
    }

    if patterns.is_empty() {
      return Err(language.entry.map_or_else(Vec::new, |entry| {
        language.parse_holes(pattern, entry).errors
      }));
    }

    let names = Self::holes(language, pattern)
      .into_iter()
      .map(|range| pattern[range.start + 1..range.end].to_owned())
      .filter(|name| name != "_")
      .collect();

    Ok(Self {
      language,
      names,
      patterns,
    })
  }

  pub fn rewrite(
    &self,
    text: &str,
    replacement: &str,
  ) -> Result<String, Vec<Diagnostic>> {
    let holes = Self::holes(self.language, replacement);

    let unknown = holes
      .iter()
      .filter(|range| {
        !self
          .names
          .contains(&replacement[range.start + 1..range.end])
      })
      .map(|range| {
        Diagnostic::new(
          format!("unknown metavariable `{}`", &replacement[range.clone()]),
          range.clone(),
        )
      })
      .collect::<Vec<Diagnostic>>();

    if !unknown.is_empty() {
      return Err(unknown);
    }

    let mut output = text.to_owned();

    for found in self
      .find(&self.language.parse(text).syntax())
      .into_iter()
      .rev()
    {
      let mut substituted = String::new();

      let mut position = 0;

      for range in &holes {
        let binding = &found.bindings[&replacement[range.start + 1..range.end]];
        substituted.push_str(&replacement[position..range.start]);
        substituted.push_str(&text[binding.clone()]);
        position = range.end;
      }

      substituted.push_str(&replacement[position..]);

      output.replace_range(found.range, &substituted);
    }

    Ok(output)
  }

  fn strip(language: &Language, root: SyntaxNode) -> Option<SyntaxElement> {
    let mut element = SyntaxElement::Node(root);

    loop {
      let NodeOrToken::Node(node) = &element else {
        return Some(element);
      };

      let children = node
        .children_with_tokens()
        .filter(|child| !language.trivia(child.kind()))
        .collect::<Vec<SyntaxElement>>();

      match children.as_slice() {
        [child] => element = child.clone(),
        _ if node.kind() == SyntaxKind::ROOT => return None,
        _ => return Some(element),
      }
    }
  }

  fn tokens(&self, element: &SyntaxElement) -> Vec<(SyntaxKind, String)> {
    let tokens = match element {
      NodeOrToken::Node(node) => node
        .descendants_with_tokens()
        .filter_map(NodeOrToken::into_token)
        .collect(),
      NodeOrToken::Token(token) => vec![token.clone()],
    };

    tokens
      .into_iter()
      .filter(|token| !self.language.trivia(token.kind()))
      .map(|token| (token.kind(), token.text().to_owned()))
      .collect()
  }

  fn unify(
    &self,
    pattern: &SyntaxElement,
    target: &SyntaxElement,
  ) -> Option<BTreeMap<String, Range<usize>>> {
    let mut bindings = BTreeMap::new();

    if !self.matches(pattern, target, &mut bindings) {
      return None;
    }

    Some(
      bindings
        .into_iter()
        .map(|(name, element)| (name, element.text_range().into()))
        .collect(),
    )
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn find() {
    type Bindings<'a> = &'a [(&'a str, Range<usize>)];

    #[track_caller]
    fn case(pattern: &str, text: &str, expected: &[(Range<usize>, Bindings)]) {
      let language = r"
        grammar foo;
        token bar = /[a-z]+/;
        trivia space = / +/;
        Baz = Qux*;
        Qux = 'let' bar '=' Quux ';';
        Quux = Corge: Quux '+' Quux @prec(1, left) | Grault: '(' Quux ')' | Garply: bar;
      "
      .parse::<Language>()
      .unwrap();

      let search = Search::new(&language, pattern).unwrap();

      assert_eq!(
        search.find(&language.parse(text).syntax()),
        expected
          .iter()
          .map(|(range, bindings)| Match {
            bindings: bindings
              .iter()
              .map(|(name, range)| ((*name).to_owned(), range.clone()))
              .collect(),
            range: range.clone(),
          })
          .collect::<Vec<Match>>(),
      );
    }

    case(
      "$a + $b",
      "let a = b + (c + d);",
      &[(8..19, &[("a", 8..9), ("b", 12..19)])],
    );
    case(
      "$a + $a",
      "let a = b + b; let c = b + c;",
      &[(8..13, &[("a", 8..9)])],
    );
    case("let $_ = $a;", "let a = b;", &[(0..10, &[("a", 8..9)])]);
    case("b", "let a = b + b;", &[(8..9, &[]), (12..13, &[])]);
  }

  #[test]
  fn rewrite() {
    #[track_caller]
    fn case(
      pattern: &str,
      replacement: &str,
      text: &str,
      expected: Result<&str, Vec<Diagnostic>>,
    ) {
      let language = r"
        grammar foo;
        token bar = /[a-z]+/;
        trivia space = / +/;
        Baz = Qux*;
        Qux = 'let' bar '=' Quux ';';
        Quux = Corge: Quux '+' Quux @prec(1, left) | Grault: '(' Quux ')' | Garply: bar;
      "
      .parse::<Language>()
      .unwrap();

      assert_eq!(
        Search::new(&language, pattern)
          .unwrap()
          .rewrite(text, replacement),
        expected.map(str::to_owned),
      );
    }

    case(
      "$a + $b",
      "$b + $a",
      "let a = b + (c + d); let e = f;",
      Ok("let a = (c + d) + b; let e = f;"),
    );
    case(
      "$a + $_",
      "$a + $b",
      "let a = b;",
      Err(vec![Diagnostic::new("unknown metavariable `$b`", 5..7)]),
    );
  }

  #[test]
  fn invalid() {
    let language = "grammar foo; Bar = 'baz';".parse::<Language>().unwrap();

    assert_eq!(
      Search::new(&language, "qux").err().unwrap(),
      vec![Diagnostic::new("expected `'baz'`, found `q`", 0..1)],
    );
  }
}
