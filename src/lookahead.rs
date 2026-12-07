use super::*;

pub(crate) type Sequences<'src> = BTreeSet<Sequence<'src>>;

pub(crate) const EOF: &str = "eof";

pub(crate) struct Lookahead<'src> {
  first: HashMap<&'src str, Sequences<'src>>,
  follow: HashMap<&'src str, Sequences<'src>>,
}

impl<'src> Lookahead<'src> {
  pub(crate) fn concat(
    prefixes: &Sequences<'src>,
    suffixes: &Sequences<'src>,
  ) -> Sequences<'src> {
    let mut heads = suffixes
      .iter()
      .map(|suffix| suffix.as_slice().first().copied())
      .collect::<Vec<Option<Terminal>>>();

    heads.dedup();

    let mut sequences = BTreeSet::new();

    for prefix in prefixes {
      if prefix.complete() {
        sequences.insert(*prefix);
      } else if prefix.as_slice().is_empty() {
        sequences.extend(suffixes.iter().copied());
      } else {
        for head in &heads {
          sequences.insert(head.map_or(*prefix, |head| prefix.push(head)));
        }
      }
    }

    sequences
  }

  pub(crate) fn continuation(&self, rule: &Rule<'src>) -> Sequences<'src> {
    self.follow.get(rule.name.text).cloned().unwrap_or_default()
  }

  pub(crate) fn first(&self, expression: &Expression<'src>) -> Sequences<'src> {
    match expression {
      Expression::Annotated { expression, .. }
      | Expression::Field { expression, .. } => self.first(expression),
      Expression::Eof(_) => BTreeSet::from([Sequence::from(Terminal::End)]),
      Expression::Literal(token) => {
        BTreeSet::from([Sequence::from(Terminal::Token(token.text))])
      }
      Expression::Name(token) => match self.first.get(token.text) {
        Some(first) => first.clone(),
        None => BTreeSet::from([Sequence::from(Terminal::Token(token.text))]),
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
          sequences.insert(Sequence::default());
        }

        sequences
      }
      Expression::Sequence(expressions) => expressions.iter().fold(
        BTreeSet::from([Sequence::default()]),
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
      lookahead.follow.insert(
        entry.name.text,
        BTreeSet::from([Sequence::from(Terminal::End)]),
      );
    }

    let mut pending = rules
      .iter()
      .map(|rule| rule.name.text)
      .collect::<BTreeSet<&str>>();

    while let Some(name) = pending.pop_first() {
      let mut additions = Vec::new();

      for rule in rules.iter().filter(|rule| rule.name.text == name) {
        let continuation = lookahead.continuation(rule);

        for alternative in &rule.alternatives {
          lookahead.walk(
            &alternative.expression,
            &continuation,
            &mut |expression, continuation| {
              if let Expression::Name(token) = expression
                && lookahead.first.contains_key(token.text)
              {
                for sequence in continuation {
                  additions.push((token.text, *sequence));
                }
              }
            },
          );
        }
      }

      for (name, sequence) in additions {
        if lookahead.follow.entry(name).or_default().insert(sequence) {
          pending.insert(name);
        }
      }
    }

    lookahead
  }

  pub(crate) fn overlap<'a>(
    a: &'a Sequences<'src>,
    b: &'a Sequences<'src>,
  ) -> Option<&'a Sequence<'src>> {
    a.iter().find_map(|a| {
      b.iter().find(|b| a.overlaps(b)).map(|b| {
        if a.as_slice().len() < b.as_slice().len() {
          a
        } else {
          b
        }
      })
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
        let mut first = self.first(repetition);
        first.insert(Sequence::default());
        Self::concat(&first, continuation)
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
      Expression::Eof(_) | Expression::Literal(_) | Expression::Name(_) => {}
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

#[cfg(test)]
mod tests {
  use super::*;

  fn sequences<'src>(sequences: &[&[&'src str]]) -> Sequences<'src> {
    sequences
      .iter()
      .map(|sequence| {
        sequence
          .iter()
          .fold(Sequence::default(), |sequence, &token| {
            sequence.push(Terminal::Token(token))
          })
      })
      .collect()
  }

  #[test]
  fn first() {
    #[track_caller]
    fn case(expression: &str, expected: &[&[&str]]) {
      let source = format!("grammar foo; Foo = {expression};");

      let grammar = Parser::parse(&source).unwrap();

      assert_eq!(
        Lookahead::new(&grammar)
          .first(&grammar.rules[0].alternatives[0].expression),
        sequences(expected),
      );
    }

    case("'a'?", &[&[], &["'a'"]]);
    case("'a'*", &[&[], &["'a'"], &["'a'", "'a'"]]);
    case("'a'+", &[&["'a'"], &["'a'", "'a'"]]);
  }

  #[test]
  fn overlap() {
    let short = sequences(&[&["foo"]]);

    let long = sequences(&[&["foo", "bar"]]);

    assert_eq!(Lookahead::overlap(&short, &long), short.first());
    assert_eq!(Lookahead::overlap(&long, &short), short.first());
  }
}
