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
  fn bind(
    &self,
    hole: &SyntaxToken,
    targets: &[SyntaxElement],
    offset: usize,
    captures: &mut BTreeMap<String, Capture>,
  ) -> bool {
    let name = Self::name(hole.text());

    if name == "_" {
      return true;
    }

    let capture = Capture {
      range: match (targets.first(), targets.last()) {
        (Some(first), Some(last)) => {
          usize::from(first.text_range().start())
            ..usize::from(last.text_range().end())
        }
        _ => offset..offset,
      },
      tokens: targets
        .iter()
        .flat_map(|target| self.tokens(target))
        .collect(),
    };

    if let Some(bound) = captures.get(name) {
      return bound.tokens == capture.tokens;
    }

    captures.insert(name.into(), capture);

    true
  }

  fn children(&self, node: &SyntaxNode) -> Vec<SyntaxElement> {
    node
      .children_with_tokens()
      .filter(|child| !self.language.trivia(child.kind()))
      .collect()
  }

  fn ellipsis(element: &SyntaxElement) -> Option<&SyntaxToken> {
    match element {
      NodeOrToken::Token(token)
        if token.kind() == SyntaxKind::HOLE
          && token.text().starts_with("$$$") =>
      {
        Some(token)
      }
      _ => None,
    }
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
    captures: &mut BTreeMap<String, Capture>,
  ) -> bool {
    match (pattern, target) {
      (NodeOrToken::Token(hole), _) if hole.kind() == SyntaxKind::HOLE => {
        let offset = usize::from(target.text_range().start());
        self.bind(hole, slice::from_ref(target), offset, captures)
      }
      (NodeOrToken::Token(pattern), NodeOrToken::Token(target)) => {
        pattern.kind() == target.kind() && pattern.text() == target.text()
      }
      (NodeOrToken::Node(pattern), NodeOrToken::Node(target)) => {
        pattern.kind() == target.kind()
          && self.sequence(
            &self.children(pattern),
            &self.children(target),
            usize::from(target.text_range().end()),
            captures,
          )
      }
      _ => false,
    }
  }

  fn name(hole: &str) -> &str {
    hole.trim_start_matches('$')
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
      .map(|range| Self::name(&pattern[range]).to_owned())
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
  ) -> Result<String, RewriteError> {
    let holes = Self::holes(self.language, replacement);

    let unknown = holes
      .iter()
      .filter(|range| {
        !self
          .names
          .contains(Self::name(&replacement[(*range).clone()]))
      })
      .map(|range| {
        Diagnostic::new(
          format!("unknown metavariable `{}`", &replacement[range.clone()]),
          range.clone(),
        )
      })
      .collect::<Vec<Diagnostic>>();

    if !unknown.is_empty() {
      return Err(RewriteError::Replacement(unknown));
    }

    let parse = self.language.parse(text);

    let mut output = text.to_owned();

    for found in self.find(&parse.syntax()).into_iter().rev() {
      let mut substituted = String::new();

      let mut position = 0;

      for range in &holes {
        let binding = &found.bindings[Self::name(&replacement[range.clone()])];
        substituted.push_str(&replacement[position..range.start]);
        substituted.push_str(&text[binding.clone()]);
        position = range.end;
      }

      substituted.push_str(&replacement[position..]);

      output.replace_range(found.range, &substituted);
    }

    let errors = self.language.parse(&output).errors;

    if parse.errors.is_empty() && !errors.is_empty() {
      return Err(RewriteError::Syntax { errors, output });
    }

    Ok(output)
  }

  fn sequence(
    &self,
    patterns: &[SyntaxElement],
    targets: &[SyntaxElement],
    end: usize,
    captures: &mut BTreeMap<String, Capture>,
  ) -> bool {
    let Some((pattern, patterns)) = patterns.split_first() else {
      return targets.is_empty();
    };

    if let Some(ellipsis) = Self::ellipsis(pattern) {
      for count in 0..=targets.len() {
        let offset = targets
          .get(count)
          .map_or(end, |target| usize::from(target.text_range().start()));

        let mut attempt = captures.clone();

        if self.bind(ellipsis, &targets[..count], offset, &mut attempt)
          && self.sequence(patterns, &targets[count..], end, &mut attempt)
        {
          *captures = attempt;
          return true;
        }
      }

      return false;
    }

    let Some((target, targets)) = targets.split_first() else {
      return false;
    };

    self.matches(pattern, target, captures)
      && self.sequence(patterns, targets, end, captures)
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
    let mut captures = BTreeMap::new();

    if !self.matches(pattern, target, &mut captures) {
      return None;
    }

    Some(
      captures
        .into_iter()
        .map(|(name, capture)| (name, capture.range))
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
        Baz = (Qux | Waldo)*;
        Qux = 'let' bar '=' Quux ';';
        Quux = Corge: Quux '+' Quux @prec(1, left) | Grault: '(' Quux ')' | Garply: bar;
        Waldo = '[' ('-' bar | '+' bar)* ']';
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
    case(
      "let $a = $$$b + $c;",
      "let a = b + c + d;",
      &[(0..18, &[("a", 4..5), ("b", 8..13), ("c", 16..17)])],
    );
    case(
      "[$$$a]",
      "[] [- b + c]",
      &[(0..2, &[("a", 1..1)]), (3..12, &[("a", 4..11)])],
    );
    case(
      "[$$$a + $b]",
      "[- c + d]",
      &[(0..9, &[("a", 1..4), ("b", 7..8)])],
    );
  }

  #[test]
  fn rewrite() {
    #[track_caller]
    fn case(
      pattern: &str,
      replacement: &str,
      text: &str,
      expected: Result<&str, RewriteError>,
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
      Err(RewriteError::Replacement(vec![Diagnostic::new(
        "unknown metavariable `$b`",
        5..7,
      )])),
    );
    case(
      "let $a = $b;",
      "let $a = ;",
      "let a = b;",
      Err(RewriteError::Syntax {
        errors: vec![Diagnostic::new(
          "expected one of `'('`, `bar`, found `;`",
          8..9,
        )],
        output: "let a = ;".into(),
      }),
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
