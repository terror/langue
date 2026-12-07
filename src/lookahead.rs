use super::*;

pub(crate) type Sequences<'src> = BTreeSet<Vec<&'src str>>;

pub(crate) const END: &str = "end of file";

pub(crate) const EOF: &str = "eof";

pub(crate) struct Lookahead<'src> {
  first: HashMap<&'src str, Sequences<'src>>,
  follow: HashMap<&'src str, BTreeSet<&'src str>>,
}

impl<'src> Lookahead<'src> {
  pub(crate) fn concat(
    prefixes: &Sequences<'src>,
    suffixes: &Sequences<'src>,
  ) -> Sequences<'src> {
    let mut sequences = BTreeSet::new();

    for prefix in prefixes {
      if prefix.len() >= 2 || prefix.last() == Some(&END) {
        sequences.insert(prefix.clone());
        continue;
      }

      for suffix in suffixes {
        sequences
          .insert(prefix.iter().chain(suffix).take(2).copied().collect());
      }
    }

    sequences
  }

  pub(crate) fn continuation(&self, rule: &Rule<'src>) -> Sequences<'src> {
    self
      .follow
      .get(rule.name.text)
      .into_iter()
      .flatten()
      .map(|terminal| vec![*terminal])
      .collect()
  }

  pub(crate) fn first(&self, expression: &Expression<'src>) -> Sequences<'src> {
    match expression {
      Expression::Annotated { expression, .. }
      | Expression::Field { expression, .. } => self.first(expression),
      Expression::Atom(token) if token.text == EOF => {
        BTreeSet::from([vec![END]])
      }
      Expression::Atom(token) => match self.first.get(token.text) {
        Some(first) if token.kind == TokenKind::Ident => first.clone(),
        _ => BTreeSet::from([vec![token.text]]),
      },
      Expression::Choice(expressions) => expressions
        .iter()
        .flat_map(|expression| self.first(expression))
        .collect(),
      Expression::Repetition {
        expression,
        operator,
      } => {
        let first = self.first(expression);

        let mut sequences = first.clone();

        if operator.kind != TokenKind::Question {
          sequences.extend(Self::concat(&first, &first));
        }

        if operator.kind != TokenKind::Plus {
          sequences.insert(Vec::new());
        }

        sequences
      }
      Expression::Sequence(expressions) => expressions.iter().fold(
        BTreeSet::from([Vec::new()]),
        |sequences, expression| {
          Self::concat(&sequences, &self.first(expression))
        },
      ),
    }
  }

  pub(crate) fn new(grammar: &Grammar<'src>) -> Self {
    let rules = &grammar.rules;

    let mut lookahead = Self {
      first: rules
        .iter()
        .map(|rule| (rule.name.text, BTreeSet::new()))
        .collect(),
      follow: HashMap::new(),
    };

    loop {
      let mut changed = false;

      for rule in rules {
        let first = rule
          .alternatives
          .iter()
          .flat_map(|alternative| lookahead.first(&alternative.expression))
          .collect::<Sequences>();

        if first.len() > lookahead.first[rule.name.text].len() {
          lookahead.first.insert(rule.name.text, first);
          changed = true;
        }
      }

      if !changed {
        break;
      }
    }

    if let Some(entry) = grammar.entry() {
      lookahead
        .follow
        .insert(entry.name.text, BTreeSet::from([END]));
    }

    loop {
      let mut additions = Vec::new();

      for rule in rules {
        let continuation = lookahead.continuation(rule);

        for alternative in &rule.alternatives {
          lookahead.walk(
            &alternative.expression,
            &continuation,
            &mut |expression, continuation| {
              if let Expression::Atom(token) = expression
                && token.kind == TokenKind::Ident
                && lookahead.first.contains_key(token.text)
              {
                for sequence in continuation {
                  if let Some(terminal) = sequence.first() {
                    additions.push((token.text, *terminal));
                  }
                }
              }
            },
          );
        }
      }

      let mut changed = false;

      for (name, terminal) in additions {
        changed |= lookahead.follow.entry(name).or_default().insert(terminal);
      }

      if !changed {
        return lookahead;
      }
    }
  }

  pub(crate) fn overlap<'a>(
    a: &'a Sequences<'src>,
    b: &'a Sequences<'src>,
  ) -> Option<&'a Vec<&'src str>> {
    a.iter().find_map(|a| {
      b.iter()
        .find(|b| a.starts_with(b) || b.starts_with(a))
        .map(|b| if a.len() < b.len() { a } else { b })
    })
  }

  pub(crate) fn repeat(
    &self,
    repetition: &Expression<'src>,
    continuation: &Sequences<'src>,
  ) -> Sequences<'src> {
    match repetition {
      Expression::Repetition { operator, .. }
        if operator.kind != TokenKind::Question =>
      {
        Self::concat(&self.first(repetition), continuation)
      }
      _ => continuation.clone(),
    }
  }

  pub(crate) fn sequence(
    &self,
    expressions: &[Expression<'src>],
    continuation: &Sequences<'src>,
  ) -> (Sequences<'src>, Vec<Sequences<'src>>) {
    let mut continuations = Vec::new();

    let mut continuation = continuation.clone();

    for expression in expressions.iter().rev() {
      let next = Self::concat(&self.first(expression), &continuation);
      continuations.push(continuation);
      continuation = next;
    }

    continuations.reverse();

    (continuation, continuations)
  }

  pub(crate) fn walk(
    &self,
    expression: &Expression<'src>,
    continuation: &Sequences<'src>,
    f: &mut impl FnMut(&Expression<'src>, &Sequences<'src>),
  ) {
    f(expression, continuation);

    match expression {
      Expression::Annotated {
        expression: inner, ..
      }
      | Expression::Field {
        expression: inner, ..
      } => self.walk(inner, continuation, f),
      Expression::Atom(_) => {}
      Expression::Choice(expressions) => {
        for expression in expressions {
          self.walk(expression, continuation, f);
        }
      }
      Expression::Repetition {
        expression: inner, ..
      } => self.walk(inner, &self.repeat(expression, continuation), f),
      Expression::Sequence(expressions) => {
        let (_, continuations) = self.sequence(expressions, continuation);

        for (expression, continuation) in expressions.iter().zip(&continuations)
        {
          self.walk(expression, continuation, f);
        }
      }
    }
  }
}
