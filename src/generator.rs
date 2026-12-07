use super::*;

pub(crate) struct Generator<'a, 'src> {
  grammar: &'a Grammar<'src>,
  language: &'a Language,
  rules: HashMap<&'src str, &'a Rule<'src>>,
}

impl<'a, 'src> Generator<'a, 'src> {
  fn accessors(&self, name: &str) -> Vec<Accessor<'src>> {
    let mut fields = BTreeMap::<&'src str, Option<Accessor<'src>>>::new();

    let mut unnamed = BTreeMap::<&'src str, Option<Accessor<'src>>>::new();

    for alternative in self.grammar.rules.iter().flat_map(|rule| {
      rule.alternatives.iter().filter(move |alternative| {
        alternative.label.map_or(rule.name.text, |label| label.text) == name
      })
    }) {
      let mut targets = Vec::new();

      Self::targets(&alternative.expression, &mut targets);

      let mut alternative_fields = BTreeMap::new();

      let mut alternative_unnamed = BTreeMap::new();

      for (field, target, inner) in targets {
        let (key, accessors) = match field {
          Some(field) => (field, &mut alternative_fields),
          None => match inner {
            Expression::Atom(token) if token.kind == TokenKind::Ident => {
              (token.text, &mut alternative_unnamed)
            }
            _ => continue,
          },
        };

        let accessor = self.child(inner).and_then(|(child, many)| {
          let kinds = self.kinds(&child);

          match self.position(&alternative.expression, target, &kinds) {
            Position::Found {
              index: Some(index),
              many: repeated,
            } => Some(Accessor {
              child,
              index,
              many: many || repeated,
              name: key.into(),
            }),
            _ => None,
          }
        });

        accessors
          .entry(key)
          .and_modify(|existing: &mut Option<Accessor<'src>>| {
            *existing = existing.take().zip(accessor.as_ref()).and_then(
              |(existing, accessor)| {
                (existing.child == accessor.child).then_some(Accessor {
                  many: true,
                  ..existing
                })
              },
            );
          })
          .or_insert(accessor);
      }

      for (accessors, alternative) in [
        (&mut fields, alternative_fields),
        (&mut unnamed, alternative_unnamed),
      ] {
        for (key, accessor) in alternative {
          accessors
            .entry(key)
            .and_modify(|existing| {
              *existing = existing.take().zip(accessor.as_ref()).and_then(
                |(existing, accessor)| Self::merge(existing, accessor),
              );
            })
            .or_insert(accessor);
        }
      }
    }

    let mut names = ["cast", "crate", "self", "Self", "super", "syntax"]
      .into_iter()
      .map(String::from)
      .collect::<HashSet<String>>();

    let mut accessors = Vec::new();

    for accessor in fields.into_values().flatten() {
      if names.insert(accessor.name.clone()) {
        accessors.push(accessor);
      }
    }

    for mut accessor in unnamed.into_values().flatten() {
      accessor.name = Self::method(&accessor.name, accessor.many);

      if names.insert(accessor.name.clone()) {
        accessors.push(accessor);
      }
    }

    accessors
  }

  fn child(
    &self,
    expression: &Expression<'src>,
  ) -> Option<(Child<'src>, bool)> {
    match expression {
      Expression::Annotated { expression, .. } => self.child(expression),
      Expression::Atom(token) if token.text == EOF => None,
      Expression::Atom(token) => match self.rules.get(token.text) {
        Some(rule) => {
          self.typed(rule).then_some((Child::Node(token.text), false))
        }
        None => Some((Child::Tokens(vec![self.kind(token.text)]), false)),
      },
      Expression::Choice(expressions) => {
        let mut kinds = Vec::new();

        for expression in expressions {
          match expression {
            Expression::Atom(token)
              if token.text != EOF && !self.rules.contains_key(token.text) =>
            {
              kinds.push(self.kind(token.text));
            }
            _ => return None,
          }
        }

        kinds.sort_unstable();
        kinds.dedup();

        Some((Child::Tokens(kinds), false))
      }
      Expression::Repetition {
        expression,
        operator,
      } => {
        let (child, many) = self.child(expression)?;
        Some((child, many || operator.kind != TokenKind::Question))
      }
      Expression::Field { .. } | Expression::Sequence(_) => None,
    }
  }

  fn declaration(
    &self,
    rule: &Rule<'src>,
  ) -> Result<Option<Declaration<'src>>, Diagnostic> {
    let name = rule.name.text;

    if rule.annotations.has(AnnotationKind::Inline) {
      return Ok(self.variants(rule).map(
        |variants| match variants.as_slice() {
          [target] => Declaration::Alias { name, target },
          _ => self.enumeration(name, variants),
        },
      ));
    }

    let labels = Self::labels(rule);

    if labels.is_empty() {
      Ok(Some(self.structure(name)))
    } else if rule
      .alternatives
      .iter()
      .all(|alternative| alternative.label.is_some())
    {
      Ok(Some(self.enumeration(name, labels)))
    } else {
      Err(Diagnostic::new(
        format!(
          "cannot generate `{name}`: rule mixes labeled and unlabeled alternatives",
        ),
        rule.name.range(),
      ))
    }
  }

  fn enumeration(
    &self,
    name: &'src str,
    mut variants: Vec<&'src str>,
  ) -> Declaration<'src> {
    variants.sort_unstable();

    Declaration::Enumeration {
      name,
      variants: variants
        .into_iter()
        .map(|variant| (variant, self.leaves(variant)))
        .collect(),
    }
  }

  pub(crate) fn generate(
    grammar: &'a Grammar<'src>,
    language: &'a Language,
  ) -> Result<String, Vec<Diagnostic>> {
    let generator = Self {
      grammar,
      language,
      rules: grammar
        .rules
        .iter()
        .map(|rule| (rule.name.text, rule))
        .collect(),
    };

    let mut declarations = vec![Declaration::Tokens(
      grammar
        .tokens
        .iter()
        .map(|token| (token.name.text, generator.kind(token.name.text)))
        .collect(),
    )];

    let mut errors = Vec::new();

    let mut structures = HashSet::new();

    for rule in &grammar.rules {
      match generator.declaration(rule) {
        Ok(declaration) => declarations.extend(declaration),
        Err(error) => errors.push(error),
      }

      for label in Self::labels(rule) {
        if structures.insert(label) {
          declarations.push(generator.structure(label));
        }
      }
    }

    if errors.is_empty() {
      Ok(
        declarations
          .iter()
          .map(ToString::to_string)
          .collect::<String>(),
      )
    } else {
      Err(errors)
    }
  }

  fn kind(&self, name: &str) -> SyntaxKind {
    self.language.kind(name).unwrap()
  }

  fn kinds(&self, child: &Child<'src>) -> Vec<SyntaxKind> {
    match child {
      Child::Node(node) => self
        .leaves(node)
        .into_iter()
        .map(|leaf| self.kind(leaf))
        .collect(),
      Child::Tokens(kinds) => kinds.clone(),
    }
  }

  fn labels(rule: &Rule<'src>) -> Vec<&'src str> {
    let mut labels = Vec::new();

    for alternative in &rule.alternatives {
      if let Some(label) = alternative.label
        && !labels.contains(&label.text)
      {
        labels.push(label.text);
      }
    }

    labels
  }

  fn leaves(&self, name: &'src str) -> Vec<&'src str> {
    let Some(rule) = self.rules.get(name) else {
      return vec![name];
    };

    if rule.annotations.has(AnnotationKind::Inline) {
      self
        .variants(rule)
        .unwrap_or_default()
        .into_iter()
        .flat_map(|variant| self.leaves(variant))
        .collect()
    } else if rule
      .alternatives
      .iter()
      .all(|alternative| alternative.label.is_some())
    {
      Self::labels(rule)
    } else {
      vec![name]
    }
  }

  fn merge(
    existing: Accessor<'src>,
    accessor: &Accessor<'src>,
  ) -> Option<Accessor<'src>> {
    if existing.index != accessor.index || existing.many != accessor.many {
      return None;
    }

    let child = match (existing.child, &accessor.child) {
      (Child::Node(a), Child::Node(b)) if a == *b => Child::Node(a),
      (Child::Tokens(mut a), Child::Tokens(b)) => {
        a.extend(b);
        a.sort_unstable();
        a.dedup();
        Child::Tokens(a)
      }
      _ => return None,
    };

    Some(Accessor { child, ..existing })
  }

  fn method(name: &str, many: bool) -> String {
    let mut method = String::new();

    for (i, character) in name.chars().enumerate() {
      if character.is_uppercase() {
        if i > 0 {
          method.push('_');
        }

        method.extend(character.to_lowercase());
      } else {
        method.push(character);
      }
    }

    if !many {
      method
    } else if let Some(stem) = method.strip_suffix('y')
      && !stem.ends_with(['a', 'e', 'i', 'o', 'u'])
    {
      format!("{stem}ies")
    } else if method.ends_with(['s', 'x'])
      || method.ends_with("ch")
      || method.ends_with("sh")
    {
      format!("{method}es")
    } else {
      format!("{method}s")
    }
  }

  fn occurrences(
    &self,
    expression: &Expression<'src>,
    kinds: &[SyntaxKind],
    stack: &mut Vec<&'src str>,
  ) -> Option<usize> {
    match expression {
      Expression::Annotated { expression, .. }
      | Expression::Field { expression, .. } => {
        self.occurrences(expression, kinds, stack)
      }
      Expression::Atom(token) if token.text == EOF => Some(0),
      Expression::Atom(token) => match self.rules.get(token.text) {
        Some(rule) if rule.annotations.has(AnnotationKind::Inline) => {
          if stack.contains(&token.text) {
            return None;
          }

          stack.push(token.text);

          let count = Self::same(rule.alternatives.iter().map(|alternative| {
            self.occurrences(&alternative.expression, kinds, stack)
          }));

          stack.pop();

          count
        }
        Some(_) => Some(usize::from(
          self
            .leaves(token.text)
            .iter()
            .any(|leaf| kinds.contains(&self.kind(leaf))),
        )),
        None => Some(usize::from(kinds.contains(&self.kind(token.text)))),
      },
      Expression::Choice(expressions) => Self::same(
        expressions
          .iter()
          .map(|expression| self.occurrences(expression, kinds, stack)),
      ),
      Expression::Repetition { expression, .. } => {
        match self.occurrences(expression, kinds, stack) {
          Some(0) => Some(0),
          _ => None,
        }
      }
      Expression::Sequence(expressions) => {
        expressions.iter().try_fold(0, |count, expression| {
          Some(count + self.occurrences(expression, kinds, stack)?)
        })
      }
    }
  }

  fn position(
    &self,
    expression: &Expression<'src>,
    target: &Expression<'src>,
    kinds: &[SyntaxKind],
  ) -> Position {
    if ptr::eq(expression, target) {
      return Position::Found {
        index: Some(0),
        many: false,
      };
    }

    let after =
      || Position::After(self.occurrences(expression, kinds, &mut Vec::new()));

    match expression {
      Expression::Annotated { expression, .. }
      | Expression::Field { expression, .. } => {
        self.position(expression, target, kinds)
      }
      Expression::Atom(_) => after(),
      Expression::Choice(expressions) => expressions
        .iter()
        .map(|expression| self.position(expression, target, kinds))
        .find(|position| matches!(position, Position::Found { .. }))
        .unwrap_or_else(after),
      Expression::Repetition {
        expression: inner,
        operator,
      } => match self.position(inner, target, kinds) {
        Position::Found { index, many } => Position::Found {
          index,
          many: many || operator.kind != TokenKind::Question,
        },
        Position::After(_) => after(),
      },
      Expression::Sequence(expressions) => {
        let mut count = Some(0);

        for expression in expressions {
          match self.position(expression, target, kinds) {
            Position::Found { index, many } => {
              return Position::Found {
                index: count.zip(index).map(|(a, b)| a + b),
                many,
              };
            }
            Position::After(n) => count = count.zip(n).map(|(a, b)| a + b),
          }
        }

        Position::After(count)
      }
    }
  }

  fn same(mut counts: impl Iterator<Item = Option<usize>>) -> Option<usize> {
    let first = counts.next()??;
    counts.all(|count| count == Some(first)).then_some(first)
  }

  fn structure(&self, name: &'src str) -> Declaration<'src> {
    Declaration::Structure {
      accessors: self.accessors(name),
      kind: self.kind(name),
      name,
    }
  }

  fn targets<'e>(
    expression: &'e Expression<'src>,
    targets: &mut Vec<(
      Option<&'src str>,
      &'e Expression<'src>,
      &'e Expression<'src>,
    )>,
  ) {
    match expression {
      Expression::Annotated {
        expression: inner, ..
      }
      | Expression::Repetition {
        expression: inner, ..
      } => {
        Self::targets(inner, targets);
      }
      Expression::Atom(_) => targets.push((None, expression, expression)),
      Expression::Choice(expressions) | Expression::Sequence(expressions) => {
        for expression in expressions {
          Self::targets(expression, targets);
        }
      }
      Expression::Field {
        expression: inner,
        name,
      } => targets.push((Some(name.text), expression, inner)),
    }
  }

  fn typed(&self, rule: &Rule<'src>) -> bool {
    !rule.annotations.has(AnnotationKind::Inline)
      || self
        .variants(rule)
        .is_some_and(|variants| !variants.is_empty())
  }

  fn variants(&self, rule: &Rule<'src>) -> Option<Vec<&'src str>> {
    let mut variants = Vec::new();

    for alternative in &rule.alternatives {
      let Expression::Atom(token) = &alternative.expression else {
        return None;
      };

      if alternative.label.is_some() {
        return None;
      }

      if self.rules.contains_key(token.text) && !variants.contains(&token.text)
      {
        variants.push(token.text);
      }
    }

    Some(variants)
  }
}
