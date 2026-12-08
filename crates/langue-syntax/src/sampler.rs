use super::*;

const ATTEMPTS: usize = 64;

const REPEAT: u32 = 3;

pub struct Sampler<'a> {
  coverage: Option<Coverage>,
  depth: usize,
  heights: Vec<u32>,
  language: &'a Language,
  regexes: HashMap<SyntaxKind, hir::Hir>,
  rng: fastrand::Rng,
}

impl<'a> Sampler<'a> {
  fn append(
    &mut self,
    text: &str,
    kinds: &[SyntaxKind],
  ) -> Option<(String, String)> {
    let kind = *kinds.last()?;

    let base = self.language.immediates.base(kind);

    for _ in 0..ATTEMPTS {
      let lexeme = self.lexeme(base)?;

      if let Some(candidate) = self.attach(text, kinds, &lexeme) {
        return Some((candidate, lexeme));
      }
    }

    None
  }

  fn attach(
    &self,
    text: &str,
    kinds: &[SyntaxKind],
    lexeme: &str,
  ) -> Option<String> {
    let kind = *kinds.last()?;

    let base = self.language.immediates.base(kind);

    for separator in [" ", ""] {
      if (text.is_empty()
        || text.ends_with(char::is_whitespace)
        || base != kind)
        && !separator.is_empty()
      {
        continue;
      }

      let candidate = format!("{text}{separator}{lexeme}");

      if self.lexes(&candidate, kinds) {
        return Some(candidate);
      }
    }

    None
  }

  fn character(
    rng: &mut fastrand::Rng,
    class: &hir::ClassUnicode,
  ) -> Option<char> {
    let mut printable =
      hir::ClassUnicode::new([hir::ClassUnicodeRange::new(' ', '~')]);

    printable.intersect(class);

    let class = if printable.ranges().is_empty() {
      class
    } else {
      &printable
    };

    let size = |range: &hir::ClassUnicodeRange| {
      u32::from(range.end()) - u32::from(range.start()) + 1
    };

    let total = class.ranges().iter().map(size).sum::<u32>();

    if total == 0 {
      return None;
    }

    let mut index = rng.u32(..total);

    for range in class.ranges() {
      if index < size(range) {
        return char::from_u32(u32::from(range.start()) + index);
      }

      index -= size(range);
    }

    None
  }

  fn choose(
    &mut self,
    branches: &[(&'a Term, usize)],
    depth: usize,
  ) -> Option<usize> {
    if branches.is_empty() {
      return None;
    }

    if depth >= self.depth {
      return branches
        .iter()
        .enumerate()
        .min_by_key(|(_, (term, _))| Self::height(&self.heights, term))
        .map(|(index, _)| index);
    }

    let open = (0..branches.len())
      .filter(|index| !Self::ends(branches[*index].0))
      .collect::<Vec<usize>>();

    let open = if open.is_empty() {
      (0..branches.len()).collect()
    } else {
      open
    };

    let fresh = open
      .iter()
      .copied()
      .filter(|index| self.fresh(branches[*index].1))
      .collect::<Vec<usize>>();

    if fresh.is_empty() {
      Some(open[self.rng.usize(..open.len())])
    } else {
      Some(fresh[self.rng.usize(..fresh.len())])
    }
  }

  fn count(&mut self, repetition: &Repetition, depth: usize) -> u32 {
    let operator = repetition.operator;

    let min = u32::from(operator == TokenKind::Plus);

    if depth >= self.depth {
      return min;
    }

    if self.fresh(repetition.point) {
      return min + 1;
    }

    let max = if operator == TokenKind::Question {
      1
    } else {
      REPEAT
    };

    self.rng.u32(min..=max)
  }

  #[must_use]
  pub fn cover(&mut self) -> (Vec<String>, Coverage) {
    let language = self.language;

    let mut samples = Vec::new();

    let mut coverage = Coverage::new(language);

    for _ in 0..ATTEMPTS.saturating_mul(language.points.len().max(1)) {
      if coverage.covered() == coverage.total() {
        break;
      }

      self.coverage = Some(coverage.clone());

      let Some(sample) = self.sample() else {
        continue;
      };

      if !language.parse(&sample).errors.is_empty() {
        continue;
      }

      let mut next = coverage.clone();

      next.record(language, &sample);

      if next.covered() > coverage.covered() {
        samples.push(sample);
        coverage = next;
      }
    }

    self.coverage = None;

    (samples, coverage)
  }

  fn ends(term: &Term) -> bool {
    match term {
      Term::Bind { term, .. } | Term::Label { term, .. } | Term::Type(term) => {
        Self::ends(term)
      }
      Term::Choice { branches, .. } => {
        branches.iter().any(|branch| Self::ends(&branch.term))
      }
      Term::Eof { .. } => true,
      Term::Repetition(repetition) => Self::ends(&repetition.term),
      Term::Rule(_) | Term::Token { .. } => false,
      Term::Sequence(terms) => terms.iter().any(Self::ends),
    }
  }

  fn extend(&mut self, depth: usize, operators: &[Operator]) -> bool {
    if depth >= self.depth {
      return false;
    }

    let fresh = operators
      .iter()
      .any(|operator| self.fresh(operator.branch.point));

    self.rng.u8(..4) == 0 || (fresh && self.rng.bool())
  }

  fn fresh(&self, point: usize) -> bool {
    self
      .coverage
      .as_ref()
      .is_some_and(|coverage| !coverage.covers(point))
  }

  fn generate(rng: &mut fastrand::Rng, hir: &hir::Hir, text: &mut String) {
    match hir.kind() {
      hir::HirKind::Alternation(alternatives) => {
        let alternative = &alternatives[rng.usize(..alternatives.len())];
        Self::generate(rng, alternative, text);
      }
      hir::HirKind::Capture(capture) => Self::generate(rng, &capture.sub, text),
      hir::HirKind::Class(hir::Class::Bytes(class)) => {
        text.extend(
          class
            .to_unicode_class()
            .and_then(|class| Self::character(rng, &class)),
        );
      }
      hir::HirKind::Class(hir::Class::Unicode(class)) => {
        text.extend(Self::character(rng, class));
      }
      hir::HirKind::Concat(elements) => {
        for element in elements {
          Self::generate(rng, element, text);
        }
      }
      hir::HirKind::Empty | hir::HirKind::Look(_) => {}
      hir::HirKind::Literal(hir::Literal(bytes)) => {
        text.extend(str::from_utf8(bytes));
      }
      hir::HirKind::Repetition(repetition) => {
        let max = repetition
          .max
          .unwrap_or(u32::MAX)
          .min(repetition.min.saturating_add(REPEAT));

        for _ in 0..rng.u32(repetition.min..=max) {
          Self::generate(rng, &repetition.sub, text);
        }
      }
    }
  }

  fn height(heights: &[u32], term: &Term) -> u32 {
    match term {
      Term::Bind { term, .. } | Term::Label { term, .. } | Term::Type(term) => {
        Self::height(heights, term)
      }
      Term::Choice { branches, .. } => branches
        .iter()
        .map(|branch| Self::height(heights, &branch.term))
        .min()
        .unwrap_or(u32::MAX),
      Term::Eof { .. } | Term::Token { .. } => 0,
      Term::Repetition(repetition) => {
        if repetition.operator == TokenKind::Plus {
          Self::height(heights, &repetition.term)
        } else {
          0
        }
      }
      Term::Rule(index) => heights[*index],
      Term::Sequence(terms) => terms
        .iter()
        .map(|term| Self::height(heights, term))
        .max()
        .unwrap_or(0),
    }
  }

  fn heights(language: &Language) -> Vec<u32> {
    let mut heights = vec![u32::MAX; language.productions.len()];

    loop {
      let next = language
        .productions
        .iter()
        .map(|production| {
          production
            .branches
            .iter()
            .map(|(_, branch)| Self::height(&heights, &branch.term))
            .min()
            .unwrap_or(u32::MAX)
            .saturating_add(1)
        })
        .collect::<Vec<u32>>();

      if next == heights {
        return heights;
      }

      heights = next;
    }
  }

  pub(crate) fn lexeme(&mut self, kind: SyntaxKind) -> Option<String> {
    if let Some(hir) = self.regexes.get(&kind) {
      let mut text = String::new();
      Self::generate(&mut self.rng, hir, &mut text);
      return Some(text);
    }

    self
      .language
      .patterns
      .iter()
      .find(|(other, _)| *other == kind)
      .and_then(|(_, pattern)| match pattern {
        Pattern::Literal(text) => Some(text.clone()),
        Pattern::Regex(_) => None,
      })
  }

  fn lexes(&self, text: &str, kinds: &[SyntaxKind]) -> bool {
    let lexemes = self
      .language
      .lex(text)
      .into_iter()
      .filter(|lexeme| {
        !self.language.trivia(lexeme.kind)
          && self.language.layout(lexeme.kind).is_none()
      })
      .collect::<Vec<Lexeme>>();

    let kinds = kinds
      .iter()
      .filter(|kind| self.language.layout(**kind).is_none())
      .collect::<Vec<&SyntaxKind>>();

    lexemes.len() == kinds.len()
      && lexemes.iter().zip(kinds).all(|(lexeme, kind)| {
        self
          .language
          .accepts(lexeme.kind, self.language.immediates.base(*kind))
      })
  }

  #[must_use]
  pub fn new(language: &'a Language, seed: u64, depth: usize) -> Self {
    Self {
      coverage: None,
      depth,
      heights: Self::heights(language),
      language,
      regexes: language
        .patterns
        .iter()
        .filter_map(|(kind, pattern)| match pattern {
          Pattern::Literal(_) => None,
          Pattern::Regex(regex) => {
            Some((*kind, regex_syntax::parse(regex.as_str()).ok()?))
          }
        })
        .collect(),
      rng: fastrand::Rng::with_seed(seed),
    }
  }

  fn operator<'b>(&mut self, operators: &'b [Operator]) -> &'b Operator {
    let fresh = operators
      .iter()
      .filter(|operator| self.fresh(operator.branch.point))
      .collect::<Vec<&Operator>>();

    if fresh.is_empty() {
      &operators[self.rng.usize(..operators.len())]
    } else {
      fresh[self.rng.usize(..fresh.len())]
    }
  }

  fn production(
    &mut self,
    index: usize,
    depth: usize,
    skeleton: &mut Skeleton<'a>,
  ) {
    let language = self.language;

    let production = &language.productions[index];

    let start = skeleton.kinds.len();

    if !production.prefix.is_empty() && self.extend(depth, &production.prefix) {
      let operator = self.operator(&production.prefix);
      self.term(&operator.branch.term, depth, skeleton);
      self.production(index, depth + 1, skeleton);
      skeleton.node(language, operator.kind, start);
    } else {
      let branches = production
        .branches
        .iter()
        .map(|(_, branch)| (&branch.term, branch.point))
        .collect::<Vec<(&Term, usize)>>();

      if let Some(choice) = self.choose(&branches, depth) {
        self.term(branches[choice].0, depth, skeleton);

        if let Some(kind) = production.branches[choice].0 {
          skeleton.node(language, kind, start);
        }
      }
    }

    while !production.operators.is_empty()
      && self.extend(depth, &production.operators)
    {
      let operator = self.operator(&production.operators);

      self.term(&operator.branch.term, depth, skeleton);

      if matches!(operator.fixity, Fixity::Left | Fixity::Right) {
        self.production(index, depth + 1, skeleton);
      }

      skeleton.node(language, operator.kind, start);
    }
  }

  fn render(&mut self, skeleton: &Skeleton) -> Option<String> {
    let mut names = BTreeMap::new();

    for (&index, binding) in &skeleton.bindings {
      if let Binding::Definition { .. } = binding {
        let kind = self.language.immediates.base(skeleton.kinds[index]);
        names.extend(self.lexeme(kind).map(|name| (index, name)));
      }
    }

    let mut resolved = BTreeMap::new();

    let mut text = String::new();

    let mut depth = 0usize;

    for index in 0..skeleton.kinds.len() {
      let kinds = &skeleton.kinds[..=index];

      match self.language.layout(skeleton.kinds[index]) {
        Some(Layout::Dedent) => {
          depth = depth.saturating_sub(1);
          continue;
        }
        Some(Layout::Indent) => {
          depth += 1;
          continue;
        }
        Some(Layout::Newline) => {
          text.push('\n');
          continue;
        }
        None => {}
      }

      if text.ends_with('\n') {
        text.push_str(&"  ".repeat(depth));
      }

      let candidates =
        skeleton.candidates(self.language, index, &names, &resolved);

      let chosen = if candidates.is_empty() {
        None
      } else {
        let (name, definition) =
          candidates[self.rng.usize(..candidates.len())].clone();

        self
          .attach(&text, kinds, &name)
          .map(|candidate| (candidate, name, definition))
      };

      let (candidate, lexeme, definition) = if let Some(chosen) = chosen {
        chosen
      } else {
        let (candidate, lexeme) = self.append(&text, kinds)?;
        (candidate, lexeme, None)
      };

      if let Some(definition) = definition {
        resolved.insert(index, definition);
      }

      if names.contains_key(&index) {
        names.insert(index, lexeme);
      }

      text = candidate;
    }

    Some(text)
  }

  pub fn sample(&mut self) -> Option<String> {
    let Some(entry) = self.language.entry else {
      return Some(String::new());
    };

    let language = self.language;

    iter::repeat_with(|| self.sample_rule(entry))
      .take(ATTEMPTS)
      .flatten()
      .find(|sample| language.parse(sample).errors.is_empty())
  }

  pub(crate) fn sample_rule(&mut self, rule: usize) -> Option<String> {
    for _ in 0..ATTEMPTS {
      let mut skeleton = Skeleton::default();

      self.production(rule, 0, &mut skeleton);

      if let Some(text) = self.render(&skeleton) {
        return Some(text);
      }
    }

    None
  }

  pub fn samples(&mut self, count: usize) -> Vec<String> {
    iter::repeat_with(|| self.sample())
      .take(count)
      .flatten()
      .collect()
  }

  fn term(
    &mut self,
    term: &'a Term,
    depth: usize,
    skeleton: &mut Skeleton<'a>,
  ) {
    match term {
      Term::Bind { binding, term } => {
        let index = skeleton.kinds.len();

        self.term(term, depth, skeleton);

        if skeleton.kinds.len() == index + 1 {
          skeleton.bindings.insert(index, binding);
        }
      }
      Term::Label { term, .. } | Term::Type(term) => {
        self.term(term, depth, skeleton);
      }
      Term::Choice { branches, .. } => {
        let branches = branches
          .iter()
          .map(|branch| (&branch.term, branch.point))
          .collect::<Vec<(&Term, usize)>>();

        if let Some(choice) = self.choose(&branches, depth) {
          self.term(branches[choice].0, depth, skeleton);
        }
      }
      Term::Eof { .. } => {}
      Term::Repetition(repetition) => {
        for _ in 0..self.count(repetition, depth) {
          self.term(&repetition.term, depth, skeleton);
        }
      }
      Term::Rule(index) => self.production(*index, depth + 1, skeleton),
      Term::Sequence(terms) => {
        for term in terms {
          self.term(term, depth, skeleton);
        }
      }
      Term::Token { kind, .. } => skeleton.kinds.push(*kind),
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn cover() {
    let language = "
      grammar foo;
      token bar = /[a-z]/;
      trivia space = / +/;
      Baz = Qux*;
      Qux = Quux: bar '?'? | Corge: '(' (bar | '!') ')';
    "
    .parse::<Language>()
    .unwrap();

    let (samples, coverage) = Sampler::new(&language, 0, 8).cover();

    assert_eq!(coverage.covered(), coverage.total());

    assert_eq!(samples, ["p ?", "( ! )", "( d )"]);
  }

  #[test]
  fn parse() {
    #[track_caller]
    fn case(grammar: &str) {
      let language = format!(
        "grammar foo; token bar = /[a-z]+/; trivia space = / +/; {grammar}"
      )
      .parse::<Language>()
      .unwrap();

      let mut sampler = Sampler::new(&language, 0, 8);

      for _ in 0..100 {
        let sample = sampler.sample().unwrap();
        assert_eq!(language.parse(&sample).errors, Vec::new(), "{sample}");
      }
    }

    case(
      "Baz =
        | Qux: Baz '+' Baz @prec(1, left)
        | Quux: '-' Baz @prec(2, prefix)
        | Corge: Baz '!' @prec(3, postfix)
        | Grault: bar;",
    );
    case("Baz = Qux*; Qux = bar '+'? @greedy | '+' bar '!';");
  }

  #[test]
  fn sample() {
    #[track_caller]
    fn case(grammar: &str, depth: usize, expected: Option<&str>) {
      let language = format!("grammar foo; {grammar}")
        .parse::<Language>()
        .unwrap();

      assert_eq!(
        Sampler::new(&language, 0, depth).sample().as_deref(),
        expected,
      );
    }

    case("Bar = '(' Bar ')' | 'baz';", 0, Some("baz"));
    case(
      "token bar = /a/; trivia baz = / /; Qux = bar bar;",
      8,
      Some("a a"),
    );
    case("Bar = 'b' 'c';", 8, Some("bc"));
    case(
      "token bar = /a/; trivia baz = / /; Qux = bar bar @immediate;",
      8,
      Some("aa"),
    );
    case(
      "layout bar: indent; layout baz: dedent; layout qux: newline; trivia quux = /\\s+/; Corge = 'a' qux bar 'b' qux baz 'c' qux;",
      8,
      Some("a\n  b\nc\n"),
    );
    case(
      "token bar = /if|a/; trivia baz = / /; Qux = 'if' bar;",
      8,
      Some("if a"),
    );
    case("Bar = Baz Baz; Baz = 'a' (eof | 'b');", 8, Some("abab"));
    case("token bar = /a+/; Baz = bar bar;", 8, None);
  }
}
