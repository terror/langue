use super::*;

pub(crate) struct Compiler<'a, 'src> {
  grammar: &'a Grammar<'src>,
  kinds: HashMap<&'src str, SyntaxKind>,
  lookahead: &'a Lookahead<'src>,
  name_kinds: HashMap<&'src str, usize>,
  names: Vec<String>,
  patterns: Vec<(SyntaxKind, Pattern)>,
  rules: HashMap<&'src str, usize>,
  trivia: HashSet<SyntaxKind>,
}

impl<'a, 'src> Compiler<'a, 'src> {
  fn binding(&self, directive: Directive<'src>) -> Option<Binding> {
    match directive {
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
    context: &'a Context<'_, 'src>,
  ) -> Result<Language, Vec<Diagnostic>> {
    let grammar = context.grammar();

    let mut compiler = Self {
      grammar,
      kinds: HashMap::new(),
      lookahead: context.lookahead(),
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

    let highlights = compiler.highlights();

    let modes = compiler.modes();

    let scanner =
      Scanner::new(&compiler.patterns, &modes, grammar.modes.len() + 1)
        .map_err(|error| {
          vec![Diagnostic::new(
            format!("failed to build literal matcher: {error}"),
            0..0,
          )]
        })?;

    Ok(Language {
      contextual: contextual.into_iter().collect(),
      entry: grammar.entry().map(|rule| compiler.rules[rule.name.text]),
      highlights,
      kinds: grammar
        .kinds
        .iter()
        .map(|kind| Kind {
          builtins: kind
            .annotations
            .directives()
            .flat_map(|directive| match directive {
              Directive::Builtin { names } => names,
              _ => Vec::new(),
            })
            .map(|name| name.text.into())
            .collect(),
          name: kind.name.text.into(),
          visibility: kind.visibility,
        })
        .collect(),
      modes,
      names: compiler.names,
      patterns: compiler.patterns,
      productions,
      scanner,
      scopes,
      trivia: compiler.trivia.into_iter().map(|kind| (kind, ())).collect(),
    })
  }

  fn contextual(&self) -> HashMap<SyntaxKind, SyntaxKind> {
    let mut contextual = HashMap::new();

    for token in &self.grammar.tokens {
      if !token.annotations.has(AnnotationKind::Contextual) {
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

  fn highlights(&self) -> Highlights {
    let literals = self.patterns.iter().filter_map(|(kind, pattern)| {
      let Pattern::Literal(text) = pattern else {
        return None;
      };

      Some((
        *kind,
        if text.chars().all(|c| c.is_alphanumeric() || c == '_') {
          "keyword"
        } else {
          "operator"
        },
      ))
    });

    let tokens = self.grammar.tokens.iter().filter_map(|token| {
      let highlight = token
        .annotations
        .directives()
        .find_map(|directive| match directive {
          Directive::Highlight { name } => Some(name.text),
          _ => None,
        })
        .or_else(|| {
          (token.trivia && token.name.text.contains("comment"))
            .then_some("comment")
        })?;

      Some((self.kinds[token.name.text], highlight))
    });

    Highlights::new(
      literals.chain(tokens),
      self.grammar.kinds.iter().map(|kind| kind.name.text),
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

  fn modes(&self) -> Modes {
    let indices = iter::once(DEFAULT_MODE)
      .chain(self.grammar.modes.iter().map(|mode| mode.text))
      .enumerate()
      .map(|(index, mode)| (mode, index))
      .collect::<HashMap<&str, usize>>();

    let mut modes = Modes::default();

    for token in &self.grammar.tokens {
      let kind = self.kinds[token.name.text];

      for directive in token.annotations.directives() {
        match directive {
          Directive::Mode { modes: names } => {
            modes.active.insert(
              kind,
              names.iter().map(|name| indices[name.text]).collect(),
            );
          }
          Directive::Pop => {
            modes.actions.insert(kind, Action::Pop);
          }
          Directive::Push { mode } => {
            modes.actions.insert(kind, Action::Push(indices[mode.text]));
          }
          _ => {}
        }
      }
    }

    modes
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
    sequences
      .iter()
      .map(|sequence| {
        sequence
          .0
          .iter()
          .map(|terminal| match terminal {
            Terminal::End => None,
            Terminal::Token(name) => Some(self.kinds[name]),
          })
          .collect()
      })
      .collect()
  }

  fn production(&self, rule: &Rule<'src>) -> Production {
    let continuation = self.lookahead.continuation(rule);

    let (operators, branches) =
      rule.alternatives.iter().partition::<Vec<&Alternative>, _>(
        |alternative| !alternative.annotations.is_empty(),
      );

    let kind = (!rule.annotations.has(AnnotationKind::Inline))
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
      .filter(|rule| rule.annotations.has(AnnotationKind::Scope))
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
          .directives()
          .find_map(|directive| self.binding(directive))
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
