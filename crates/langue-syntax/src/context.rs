use super::*;

pub struct Context<'a, 'src> {
  grammar: &'a Grammar<'src>,
  left_recursive: HashSet<&'src str>,
  lookahead: Lookahead<'src>,
  nullable: HashSet<&'src str>,
  rules: HashMap<&'src str, &'a Rule<'src>>,
  symbols: Vec<Token<'src>>,
}

impl<'a, 'src> Context<'a, 'src> {
  fn find_left_recursive(
    rules: &[Rule<'src>],
    nullable: &HashSet<&str>,
  ) -> HashSet<&'src str> {
    let edges = rules
      .iter()
      .map(|rule| {
        (
          rule.name.text,
          rule
            .alternatives
            .iter()
            .filter(|alternative| !alternative.operator())
            .flat_map(|alternative| alternative.expression.leftmost(nullable))
            .map(|reference| reference.text)
            .collect::<Vec<&str>>(),
        )
      })
      .collect::<HashMap<&str, Vec<&str>>>();

    let mut left_recursive = HashSet::new();

    for rule in rules {
      let mut visited = HashSet::new();

      let mut stack = edges.get(rule.name.text).cloned().unwrap_or_default();

      while let Some(name) = stack.pop() {
        if name == rule.name.text {
          left_recursive.insert(rule.name.text);
          break;
        }

        if visited.insert(name)
          && let Some(next) = edges.get(name)
        {
          stack.extend(next);
        }
      }
    }

    left_recursive
  }

  fn find_nullable(rules: &[Rule<'src>]) -> HashSet<&'src str> {
    let mut nullable = HashSet::new();

    loop {
      let count = nullable.len();

      for rule in rules {
        if rule.nullable(&nullable) {
          nullable.insert(rule.name.text);
        }
      }

      if nullable.len() == count {
        return nullable;
      }
    }
  }

  #[must_use]
  pub fn grammar(&self) -> &'a Grammar<'src> {
    self.grammar
  }

  pub(crate) fn left_recursive(&self, rule: &Rule) -> bool {
    self.left_recursive.contains(rule.name.text)
  }

  #[must_use]
  pub fn lookahead(&self) -> &Lookahead<'src> {
    &self.lookahead
  }

  #[must_use]
  pub fn new(grammar: &'a Grammar<'src>) -> Self {
    let nullable = Self::find_nullable(&grammar.rules);

    let mut symbols = grammar
      .rules
      .iter()
      .map(|rule| rule.name)
      .chain(grammar.tokens.iter().map(|token| token.name))
      .chain(grammar.layouts.iter().map(|layout| layout.name))
      .collect::<Vec<Token>>();

    symbols.sort_by_key(|symbol| symbol.offset);

    Self {
      grammar,
      left_recursive: Self::find_left_recursive(&grammar.rules, &nullable),
      lookahead: Lookahead::new(grammar),
      nullable,
      rules: grammar
        .rules
        .iter()
        .map(|rule| (rule.name.text, rule))
        .collect(),
      symbols,
    }
  }

  #[must_use]
  pub fn nullable(&self) -> &HashSet<&'src str> {
    &self.nullable
  }

  pub(crate) fn nullable_repetitions(
    &self,
    rule: &Rule<'src>,
  ) -> Vec<Token<'src>> {
    let mut operators = Vec::new();

    rule.walk(&mut |expression| {
      if let Expression::Repetition {
        expression,
        operator,
      } = expression
        && operator.kind != TokenKind::Question
        && expression.nullable(&self.nullable)
      {
        operators.push(*operator);
      }
    });

    operators
  }

  #[must_use]
  pub fn rule(&self, name: &str) -> Option<&'a Rule<'src>> {
    self.rules.get(name).copied()
  }

  #[must_use]
  pub fn scope_nodes(&self) -> Vec<&'src str> {
    let mut scopes = Vec::new();

    for rule in &self.grammar.rules {
      if !rule.annotations.has(AnnotationKind::Scope) {
        continue;
      }

      for node in rule.nodes() {
        if node.text == rule.name.text && rule.hidden() {
          continue;
        }

        if !scopes.contains(&node.text) {
          scopes.push(node.text);
        }
      }
    }

    scopes
  }

  pub(crate) fn symbols(&self) -> &[Token<'src>] {
    &self.symbols
  }

  pub(crate) fn well_formed(&self, rule: &Rule<'src>) -> bool {
    !self.left_recursive(rule) && self.nullable_repetitions(rule).is_empty()
  }
}
