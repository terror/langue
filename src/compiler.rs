use super::*;

pub(crate) struct Compiler<'a, 'src> {
  grammar: &'a Grammar<'src>,
  kinds: HashMap<&'src str, SyntaxKind>,
  lookahead: Lookahead<'src>,
  name_kinds: HashMap<&'src str, usize>,
  names: Vec<String>,
  patterns: Vec<(SyntaxKind, Pattern)>,
  rules: HashMap<&'src str, usize>,
  trivia: HashSet<SyntaxKind>,
}

impl<'a, 'src> Compiler<'a, 'src> {
  fn binding(&self, annotation: &Annotation<'src>) -> Option<Binding> {
    match annotation.directive()? {
      Directive::Def { kind, outer } => Some(Binding::Definition {
        kind: self.name_kinds[kind.text],
        outer: outer.is_some(),
      }),
      Directive::Ref { kinds } => Some(Binding::Reference {
        kinds: kinds
          .iter()
          .map(|kind| self.name_kinds[kind.text])
          .collect(),
      }),
      _ => None,
    }
  }

  fn branch(
    &self,
    expression: &Expression<'src>,
    continuation: &Sequences<'src>,
  ) -> Branch {
    Branch {
      prefixes: self.prefixes(&Lookahead::concat(
        &self.lookahead.first(expression),
        continuation,
      )),
      term: self.term(expression, continuation),
    }
  }

  pub(crate) fn compile(
    grammar: &'a Grammar<'src>,
  ) -> Result<Language, Vec<Diagnostic>> {
    let mut compiler = Self {
      grammar,
      kinds: HashMap::new(),
      lookahead: Lookahead::new(grammar),
      name_kinds: grammar
        .kinds
        .iter()
        .enumerate()
        .map(|(index, kind)| (kind.name.text, index))
        .collect(),
      names: vec!["ROOT".into(), "ERROR".into(), "ERROR_TOKEN".into()],
      patterns: Vec::new(),
      rules: grammar
        .rules
        .iter()
        .enumerate()
        .map(|(index, rule)| (rule.name.text, index))
        .collect(),
      trivia: HashSet::new(),
    };

    compiler.literals();
    compiler.tokens()?;
    compiler.nodes();

    let contextual = compiler.contextual();

    let productions = grammar
      .rules
      .iter()
      .map(|rule| compiler.production(rule))
      .collect();

    let scopes = compiler.scopes();

    let (highlights, legend) = compiler.highlights();

    Ok(Language {
      contextual,
      entry: grammar.entry().map(|rule| compiler.rules[rule.name.text]),
      highlights,
      kinds: grammar
        .kinds
        .iter()
        .map(|kind| Kind {
          name: kind.name.text.into(),
          visibility: kind.visibility,
        })
        .collect(),
      legend,
      names: compiler.names,
      patterns: compiler.patterns,
      productions,
      scopes,
      trivia: compiler.trivia,
    })
  }

  fn contextual(&self) -> HashMap<SyntaxKind, SyntaxKind> {
    let mut contextual = HashMap::new();

    for token in &self.grammar.tokens {
      if !token
        .annotations
        .iter()
        .any(|annotation| annotation.directive() == Some(Directive::Contextual))
      {
        continue;
      }

      let kind = self.kinds[token.name.text];

      let Some((_, regex)) = self.patterns.iter().find(|(k, _)| *k == kind)
      else {
        continue;
      };

      for (literal, pattern) in &self.patterns {
        if let Pattern::Literal(text) = pattern
          && regex.match_length(text) == Some(text.len())
        {
          contextual.entry(*literal).or_insert(kind);
        }
      }
    }

    contextual
  }

  fn highlights(&self) -> (HashMap<SyntaxKind, u32>, Vec<String>) {
    let mut highlights = HashMap::new();

    for (kind, pattern) in &self.patterns {
      if let Pattern::Literal(text) = pattern {
        highlights.insert(
          *kind,
          if text.chars().all(|c| c.is_alphanumeric() || c == '_') {
            "keyword"
          } else {
            "operator"
          },
        );
      }
    }

    for token in &self.grammar.tokens {
      let highlight = token.annotations.iter().find_map(|annotation| {
        match annotation.directive() {
          Some(Directive::Highlight { name }) => Some(name.text),
          _ => None,
        }
      });

      let highlight = match highlight {
        Some(highlight) => highlight,
        None if token.trivia && token.name.text.contains("comment") => {
          "comment"
        }
        None => continue,
      };

      highlights.insert(self.kinds[token.name.text], highlight);
    }

    let legend = highlights
      .values()
      .copied()
      .collect::<BTreeSet<&str>>()
      .into_iter()
      .collect::<Vec<&str>>();

    (
      highlights
        .into_iter()
        .map(|(kind, highlight)| {
          let index = legend.iter().position(|name| *name == highlight);
          (
            kind,
            u32::try_from(index.unwrap_or_default()).unwrap_or_default(),
          )
        })
        .collect(),
      legend.into_iter().map(str::to_owned).collect(),
    )
  }

  fn kind(&mut self, name: &'src str) -> SyntaxKind {
    *self.kinds.entry(name).or_insert_with(|| {
      let kind =
        SyntaxKind(u16::try_from(self.names.len()).unwrap_or(u16::MAX));
      self.names.push(name.into());
      kind
    })
  }

  fn label(
    &self,
    rule: &Rule<'src>,
    alternative: &Alternative<'src>,
  ) -> SyntaxKind {
    self.kinds[alternative.label.unwrap_or(rule.name).text]
  }

  fn literals(&mut self) {
    let mut literals = Vec::new();

    for rule in &self.grammar.rules {
      for alternative in &rule.alternatives {
        alternative.expression.walk(&mut |expression| {
          if let Expression::Atom(token) = expression
            && matches!(token.kind, TokenKind::Literal { .. })
          {
            literals.push(*token);
          }
        });
      }
    }

    for literal in literals {
      if !self.kinds.contains_key(literal.text) {
        let kind = self.kind(literal.text);
        self
          .patterns
          .push((kind, Pattern::Literal(literal.unescape())));
      }
    }
  }

  fn nodes(&mut self) {
    let grammar = self.grammar;

    for rule in &grammar.rules {
      self.kind(rule.name.text);

      for label in rule
        .alternatives
        .iter()
        .filter_map(|alternative| alternative.label)
      {
        self.kind(label.text);
      }
    }
  }

  fn operator(
    &self,
    rule: &Rule<'src>,
    alternative: &Alternative<'src>,
    continuation: &Sequences<'src>,
  ) -> Option<Operator> {
    let Some(Directive::Prec { fixity, precedence }) =
      alternative.annotations.first()?.directive()
    else {
      return None;
    };

    let elements = alternative.expression.elements();

    let operator = fixity.operator(elements, rule.name.text)?;

    let continuation = match fixity {
      Fixity::Postfix => continuation.clone(),
      Fixity::Left | Fixity::Prefix | Fixity::Right => {
        self.lookahead.first(elements.last()?)
      }
    };

    Some(Operator {
      branch: self.sequence(operator, &continuation),
      fixity,
      kind: self.label(rule, alternative),
      precedence,
    })
  }

  fn prefixes(&self, sequences: &Sequences) -> Prefixes {
    Prefixes(
      sequences
        .iter()
        .map(|sequence| {
          sequence
            .iter()
            .map(|terminal| (*terminal != END).then(|| self.kinds[*terminal]))
            .collect()
        })
        .collect(),
    )
  }

  fn production(&self, rule: &Rule<'src>) -> Production {
    let continuation = self.lookahead.continuation(rule);

    let (operators, branches) =
      rule.alternatives.iter().partition::<Vec<&Alternative>, _>(
        |alternative| !alternative.annotations.is_empty(),
      );

    let kind = (!rule
      .annotations
      .iter()
      .any(|annotation| annotation.directive() == Some(Directive::Inline)))
    .then(|| self.kinds[rule.name.text]);

    Production {
      branches: branches
        .into_iter()
        .map(|alternative| {
          (
            alternative
              .label
              .map_or(kind, |label| Some(self.kinds[label.text])),
            self.branch(&alternative.expression, &continuation),
          )
        })
        .collect(),
      follow: self.prefixes(&continuation),
      kind,
      operators: operators
        .into_iter()
        .filter_map(|alternative| {
          self.operator(rule, alternative, &continuation)
        })
        .collect(),
    }
  }

  fn scopes(&self) -> HashSet<SyntaxKind> {
    self
      .grammar
      .rules
      .iter()
      .filter(|rule| {
        rule
          .annotations
          .iter()
          .any(|annotation| annotation.directive() == Some(Directive::Scope))
      })
      .flat_map(|rule| {
        iter::once(rule.name).chain(
          rule
            .alternatives
            .iter()
            .filter_map(|alternative| alternative.label),
        )
      })
      .map(|name| self.kinds[name.text])
      .collect()
  }

  fn sequence(
    &self,
    expressions: &[Expression<'src>],
    continuation: &Sequences<'src>,
  ) -> Branch {
    let (first, continuations) =
      self.lookahead.sequence(expressions, continuation);

    Branch {
      prefixes: self.prefixes(&first),
      term: Term::Sequence(
        expressions
          .iter()
          .zip(&continuations)
          .map(|(expression, continuation)| self.term(expression, continuation))
          .collect(),
      ),
    }
  }

  fn term(
    &self,
    expression: &Expression<'src>,
    continuation: &Sequences<'src>,
  ) -> Term {
    match expression {
      Expression::Annotated {
        annotations,
        expression: inner,
      } => {
        let term = self.term(inner, continuation);

        match annotations
          .iter()
          .find_map(|annotation| self.binding(annotation))
        {
          Some(binding) => Term::Bind {
            binding,
            term: Box::new(term),
          },
          None => term,
        }
      }
      Expression::Field {
        expression: inner, ..
      } => self.term(inner, continuation),
      Expression::Atom(token) if token.text == EOF => Term::Eof,
      Expression::Atom(token) => match self.rules.get(token.text) {
        Some(&index) => Term::Rule(index),
        None => Term::Token(self.kinds[token.text]),
      },
      Expression::Choice(expressions) => Term::Choice(
        expressions
          .iter()
          .map(|expression| self.branch(expression, continuation))
          .collect(),
      ),
      Expression::Repetition {
        expression: inner,
        operator,
      } => {
        let repeat = self.lookahead.repeat(expression, continuation);

        Term::Repetition {
          enter: self.prefixes(&Lookahead::concat(
            &self.lookahead.first(inner),
            &repeat,
          )),
          exit: self.prefixes(continuation),
          operator: operator.kind,
          term: Box::new(self.term(inner, &repeat)),
        }
      }
      Expression::Sequence(expressions) => {
        self.sequence(expressions, continuation).term
      }
    }
  }

  fn tokens(&mut self) -> Result<(), Vec<Diagnostic>> {
    let grammar = self.grammar;

    for token in &grammar.tokens {
      let regex = Regex::new(&format!(r"\A(?:{})", token.regex.contents()))
        .map_err(|error| {
          vec![Diagnostic::new(
            format!("invalid regex: {error}"),
            token.regex.range(),
          )]
        })?;

      let kind = self.kind(token.name.text);

      if token.trivia {
        self.trivia.insert(kind);
      }

      self.patterns.push((kind, Pattern::Regex(regex)));
    }

    Ok(())
  }
}
