use super::*;

const WILDCARD: &str = "_";

#[derive(Debug, PartialEq)]
pub struct Match {
  pub bindings: BTreeMap<String, Range<usize>>,
  pub range: Range<usize>,
}

pub struct Search<'a> {
  brackets: Vec<(String, String)>,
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

    if name == WILDCARD {
      return true;
    }

    let leaves = targets
      .iter()
      .flat_map(|target| self.leaves(target))
      .collect::<Vec<SyntaxToken>>();

    let capture = Capture {
      range: Self::span(&leaves).unwrap_or(offset..offset),
      tokens: leaves
        .iter()
        .map(|token| (token.kind(), token.text().to_owned()))
        .collect(),
    };

    if let Some(bound) = captures.get(name) {
      return bound.tokens == capture.tokens;
    }

    captures.insert(name.into(), capture);

    true
  }

  fn bracket(
    &self,
    rewrite: &mut Rewrite,
    range: Range<usize>,
    input: &Range<usize>,
  ) -> usize {
    let before = &rewrite.output[..range.start];

    let inner = &rewrite.output[range.clone()];

    let after = &rewrite.output[range.end..];

    if Self::node(
      self.language,
      &self.language.parse(&rewrite.output),
      range.clone(),
    ) {
      return 0;
    }

    let Some((open, close)) = self.brackets.iter().find(|(open, close)| {
      Self::node(
        self.language,
        &self
          .language
          .parse(&format!("{before}{open}{inner}{close}{after}")),
        range.start..range.end + open.len() + close.len(),
      )
    }) else {
      return 0;
    };

    rewrite.insert(range.end, close, input.clone());
    rewrite.insert(range.start, open, input.clone());

    open.len() + close.len()
  }

  pub(crate) fn brackets(language: &Language) -> Vec<(String, String)> {
    let literal = |kind: SyntaxKind| {
      language
        .patterns
        .iter()
        .find_map(|(other, pattern)| match pattern {
          Pattern::Literal(text) if *other == kind => Some(text.clone()),
          _ => None,
        })
    };

    let mut brackets = Vec::new();

    for (index, production) in language.productions.iter().enumerate() {
      if production.operators.is_empty() {
        continue;
      }

      for (_, branch) in &production.branches {
        let Term::Sequence(terms) = &branch.term else {
          continue;
        };

        let [
          Term::Token { kind: open, .. },
          Term::Rule(rule),
          Term::Token { kind: close, .. },
        ] = terms.as_slice()
        else {
          continue;
        };

        if *rule != index {
          continue;
        }

        if let (Some(open), Some(close)) = (literal(*open), literal(*close)) {
          brackets.push((open, close));
        }
      }
    }

    brackets
  }

  fn children(&self, node: &SyntaxNode) -> Vec<SyntaxElement> {
    node
      .children_with_tokens()
      .filter(|child| !self.language.trivia(child.kind()))
      .collect()
  }

  pub(crate) fn element(
    language: &Language,
    root: &SyntaxNode,
    range: Range<usize>,
  ) -> Option<SyntaxElement> {
    let tokens = root
      .descendants_with_tokens()
      .filter_map(NodeOrToken::into_token)
      .filter(|token| {
        !language.trivia(token.kind()) || !token.text().trim().is_empty()
      })
      .collect::<Vec<SyntaxToken>>();

    let straddles = |offset: usize| {
      tokens.iter().any(|token| {
        let token = Range::<usize>::from(token.text_range());
        token.start < offset && offset < token.end
      })
    };

    let tokens = tokens
      .iter()
      .filter(|token| !language.trivia(token.kind()))
      .map(|token| Range::<usize>::from(token.text_range()))
      .collect::<Vec<Range<usize>>>();

    if straddles(range.start) || straddles(range.end) {
      return None;
    }

    let significant = |range: &Range<usize>| {
      let mut inside = tokens
        .iter()
        .filter(|token| range.start <= token.start && token.end <= range.end);

      let first = inside.next()?;

      let last = inside.next_back().unwrap_or(first);

      Some(first.start..last.end)
    };

    let range = significant(&range)?;

    let (Ok(start), Ok(end)) =
      (u32::try_from(range.start), u32::try_from(range.end))
    else {
      return None;
    };

    let element =
      root.covering_element(TextRange::new(start.into(), end.into()));

    if significant(&element.text_range().into()) != Some(range.clone()) {
      return None;
    }

    iter::successors(Some(element), |element| {
      element.parent().map(SyntaxElement::Node)
    })
    .take_while(|element| {
      significant(&element.text_range().into()) == Some(range.clone())
    })
    .last()
  }

  fn ellipsis(element: &SyntaxElement) -> Option<&SyntaxToken> {
    match element {
      NodeOrToken::Token(token) if token.kind() == SyntaxKind::ELLIPSIS => {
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

      let Some(range) = Self::span(&self.leaves(&element)) else {
        continue;
      };

      matches.push(Match { bindings, range });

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

  fn holes(language: &Language, text: &str) -> Vec<Lexeme> {
    language
      .holes(text)
      .into_iter()
      .filter(|lexeme| {
        matches!(lexeme.kind, SyntaxKind::HOLE | SyntaxKind::ELLIPSIS)
      })
      .collect()
  }

  fn leaves(&self, element: &SyntaxElement) -> Vec<SyntaxToken> {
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
      .collect()
  }

  fn matches(
    &self,
    pattern: &SyntaxElement,
    target: &SyntaxElement,
    captures: &mut BTreeMap<String, Capture>,
  ) -> bool {
    match (pattern, target) {
      (NodeOrToken::Token(hole), _)
        if matches!(hole.kind(), SyntaxKind::HOLE | SyntaxKind::ELLIPSIS) =>
      {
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
      .map(|lexeme| Self::name(&pattern[lexeme.range]).to_owned())
      .filter(|name| name != WILDCARD)
      .collect();

    Ok(Self {
      brackets: Self::brackets(language),
      language,
      names,
      patterns,
    })
  }

  pub(crate) fn node(
    language: &Language,
    parse: &Parse,
    range: Range<usize>,
  ) -> bool {
    parse.errors.is_empty()
      && (range.is_empty()
        || Self::element(language, &parse.syntax(), range).is_some())
  }

  fn parenthesize(
    &self,
    rewrite: &mut Rewrite,
    substitutions: Vec<Substitution>,
  ) {
    let parse = self.language.parse(&rewrite.output);

    for Substitution {
      captures,
      input,
      replacement,
    } in substitutions.into_iter().rev()
    {
      let mut added = 0;

      for capture in captures.into_iter().rev() {
        if !Self::node(self.language, &parse, capture.clone()) {
          added += self.bracket(rewrite, capture, &input);
        }
      }

      if !Self::node(self.language, &parse, replacement.clone()) {
        self.bracket(
          rewrite,
          replacement.start..replacement.end + added,
          &input,
        );
      }
    }
  }

  pub fn rewrite(
    &self,
    text: &str,
    replacement: &str,
  ) -> Result<Rewrite, RewriteError> {
    let holes = Self::holes(self.language, replacement);

    let unknown = holes
      .iter()
      .map(|lexeme| lexeme.range.clone())
      .filter(|range| {
        !self.names.contains(Self::name(&replacement[range.clone()]))
      })
      .map(|range| {
        Diagnostic::new(
          format!("unknown metavariable `{}`", &replacement[range.clone()]),
          range,
        )
      })
      .collect::<Vec<Diagnostic>>();

    if !unknown.is_empty() {
      return Err(RewriteError::Replacement(unknown));
    }

    let parse = self.language.parse(text);

    let mut rewrite = Rewrite::default();

    let mut position = 0;

    let mut substitutions = Vec::new();

    for found in self.find(&parse.syntax()) {
      rewrite.push(
        &text[position..found.range.start],
        position..found.range.start,
        Origin::Text,
      );

      position = found.range.end;

      substitutions.push(Self::substitute(
        &mut rewrite,
        text,
        replacement,
        &holes,
        found,
      ));
    }

    rewrite.push(&text[position..], position..text.len(), Origin::Text);

    if parse.errors.is_empty() && !substitutions.is_empty() {
      self.parenthesize(&mut rewrite, substitutions);
    }

    let errors = self.language.parse(&rewrite.output).errors;

    if parse.errors.is_empty() && !errors.is_empty() {
      return Err(RewriteError::Syntax {
        errors,
        output: rewrite.output,
      });
    }

    Ok(rewrite)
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

  fn span(tokens: &[SyntaxToken]) -> Option<Range<usize>> {
    let (Some(first), Some(last)) = (tokens.first(), tokens.last()) else {
      return None;
    };

    Some(
      usize::from(first.text_range().start())
        ..usize::from(last.text_range().end()),
    )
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

  fn substitute(
    rewrite: &mut Rewrite,
    text: &str,
    replacement: &str,
    holes: &[Lexeme],
    found: Match,
  ) -> Substitution {
    let start = rewrite.output.len();

    let mut captures = Vec::new();

    let mut offset = 0;

    for Lexeme { kind, range } in holes {
      let hole = &replacement[range.clone()];

      let Some(binding) = found.bindings.get(Self::name(hole)).cloned() else {
        continue;
      };

      rewrite.push(
        &replacement[offset..range.start],
        found.range.clone(),
        Origin::Template,
      );

      let output = rewrite.output.len()..rewrite.output.len() + binding.len();

      rewrite.push(&text[binding.clone()], binding, Origin::Capture);

      if *kind != SyntaxKind::ELLIPSIS && !output.is_empty() {
        captures.push(output);
      }

      offset = range.end;
    }

    rewrite.push(
      &replacement[offset..],
      found.range.clone(),
      Origin::Template,
    );

    Substitution {
      captures,
      input: found.range,
      replacement: start..rewrite.output.len(),
    }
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
        Baz = (Qux | Waldo | Fred)*;
        Qux = 'let' bar '=' Quux ';';
        Quux = Corge: Quux '+' Quux @prec(1, left) | Grault: '(' Quux ')' | Garply: bar;
        Waldo = '[' ('-' bar | '+' bar)* ']';
        Fred = '{' bar Plugh;
        Plugh = '!'?;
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
    case(
      "{ $a",
      "{ b {c",
      &[(0..3, &[("a", 2..3)]), (4..6, &[("a", 5..6)])],
    );
    case("", "", &[]);
  }

  #[test]
  fn node() {
    #[track_caller]
    fn case(text: &str, range: Range<usize>, expected: bool) {
      let language = r"
        grammar foo;
        token bar = /[a-z]+/;
        trivia space = / +/;
        Baz = Qux*;
        Qux = 'let' bar '=' Quux ';';
        Quux = Corge: Quux '+' Quux @prec(1, left) | Garply: bar;
      "
      .parse::<Language>()
      .unwrap();

      assert_eq!(
        Search::node(&language, &language.parse(text), range),
        expected,
      );
    }

    case("let a = b + c;", 8..9, true);
    case("let a = b + c;", 8..10, true);
    case("let a = b + c;", 8..8, true);
    case("let a = b + c;", 8..11, false);
    case("let ab = c;", 4..5, false);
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
          .rewrite(text, replacement)
          .map(|rewrite| rewrite.output),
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
      "($a)",
      "$a",
      "let a = (b) + (c + d);",
      Ok("let a = b + (c + d);"),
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
