use super::*;

pub(crate) struct Compiler<'a, 'src> {
  anchors: HashSet<&'src str>,
  grammar: &'a Grammar<'src>,
  immediates: HashMap<&'src str, SyntaxKind>,
  kinds: HashMap<&'src str, SyntaxKind>,
  lookahead: &'a Lookahead<'src>,
  name_kinds: HashMap<&'src str, usize>,
  names: Vec<String>,
  patterns: Vec<(SyntaxKind, Pattern)>,
  points: RefCell<Vec<Point>>,
  rule: Cell<usize>,
  rules: HashMap<&'src str, usize>,
  sites: RefCell<Vec<String>>,
  trivia: HashSet<SyntaxKind>,
}

impl<'a, 'src> Compiler<'a, 'src> {
  fn annotated(
    &self,
    rule: &Rule<'src>,
    annotations: &[Annotation<'src>],
    inner: &Expression<'src>,
    continuation: &Sequences,
  ) -> Term {
    let immediate = match inner {
      Expression::Literal(token) | Expression::Name(token)
        if annotations.has(AnnotationKind::Immediate) =>
      {
        self.immediates.get(token.text)
      }
      _ => None,
    };

    let term = match immediate {
      Some(kind) => Term::Token {
        kind: *kind,
        site: self.site(),
      },
      None => self.term(rule, inner, continuation),
    };

    let term = if annotations.has(AnnotationKind::Type) {
      Term::Type(Box::new(term))
    } else {
      term
    };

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

  fn binding(&self, directive: Directive<'src>) -> Option<Binding> {
    match directive {
      Directive::Def {
        field,
        kind,
        placement,
      } => Some(Binding::Definition {
        field: field.map(|field| field.text.into()),
        kind: self.name_kinds[kind.text],
        placement: placement.map(|(placement, _)| placement),
      }),
      Directive::Import => Some(Binding::Import),
      Directive::Ref {
        field,
        kinds,
        member,
      } => Some(Binding::Reference {
        field: field.map(|field| field.text.into()),
        kinds: kinds
          .iter()
          .map(|kind| self.name_kinds[kind.text])
          .collect(),
        member: member.is_some(),
      }),
      _ => None,
    }
  }

  fn branch(
    &self,
    rule: &Rule<'src>,
    expression: &Expression<'src>,
    continuation: &Sequences,
    point: usize,
  ) -> Branch {
    Branch {
      point,
      prefixes: self.prefixes(&Lookahead::concat(
        &self.lookahead.first(expression),
        continuation,
      )),
      term: self.term(rule, expression, continuation),
    }
  }

  fn choice(
    &self,
    rule: &Rule<'src>,
    expressions: &[Expression<'src>],
    continuation: &Sequences,
  ) -> Term {
    let branches = expressions
      .iter()
      .map(|expression| {
        let point = self.point(PointKind::Choice, rule, expression.range());

        self.branch(rule, expression, continuation, point)
      })
      .collect::<Vec<Branch>>();

    Term::Choice {
      dispatch: branches.iter().map(|branch| &branch.prefixes).collect(),
      branches,
      site: self.site(),
    }
  }

  pub(crate) fn compile(
    context: &'a Context<'_, 'src>,
  ) -> Result<Language, Vec<Diagnostic>> {
    let mut compiler = Self::new(context);

    compiler.literals();
    compiler.tokens()?;
    compiler.layouts();
    compiler.nodes();
    compiler.immediates();

    compiler.language()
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

  fn field(
    &self,
    rule: &Rule<'src>,
    name: Token<'src>,
    expression: &Expression<'src>,
    continuation: &Sequences,
  ) -> Term {
    let term = self.term(rule, expression, continuation);

    if self.anchors.contains(name.text) {
      Term::Label {
        name: name.text.into(),
        term: Box::new(term),
      }
    } else {
      term
    }
  }

  fn highlights(&self) -> Highlights {
    let literals = self.patterns.iter().filter_map(|(kind, pattern)| {
      let Pattern::Literal(_) = pattern else {
        return None;
      };

      let highlight = if pattern.keyword().is_some() {
        StandardHighlight::Keyword
      } else {
        StandardHighlight::Operator
      };

      Some((*kind, highlight.into()))
    });

    let tokens = self.grammar.tokens.iter().filter_map(|token| {
      let highlight = token
        .annotations
        .highlight()
        .map(|name| name.text)
        .or_else(|| {
          (token.trivia && token.name.text.contains("comment"))
            .then_some(StandardHighlight::Comment.into())
        })?;

      Some((self.kinds[token.name.text], highlight))
    });

    Highlights::new(
      literals.chain(tokens),
      self.grammar.kinds.iter().map(|kind| kind.name.text),
    )
  }

  fn immediates(&mut self) {
    let mut tokens = Vec::new();

    for rule in &self.grammar.rules {
      rule.walk(&mut |expression| tokens.extend(expression.immediate()));
    }

    for token in tokens {
      if self.rules.contains_key(token.text)
        || self.immediates.contains_key(token.text)
      {
        continue;
      }

      let Some(base) = self.kinds.get(token.text).copied() else {
        continue;
      };

      let kind =
        SyntaxKind(u16::try_from(self.names.len()).unwrap_or(u16::MAX));

      self.names.push(self.names[usize::from(base.0)].clone());

      self.immediates.insert(token.text, kind);
    }
  }

  fn imports(&self) -> bool {
    self
      .grammar
      .annotations()
      .iter()
      .any(|(_, annotation)| annotation.kind() == Some(AnnotationKind::Import))
  }

  fn injections(&self) -> Injections {
    let modes = self
      .grammar
      .modes
      .iter()
      .enumerate()
      .filter_map(|(index, mode)| {
        Some((index + 1, mode.annotations.injection()?.text.to_owned()))
      })
      .collect();

    let tokens = self
      .grammar
      .tokens
      .iter()
      .filter_map(|token| {
        Some((
          self.kinds[token.name.text],
          token.annotations.injection()?.text.to_owned(),
        ))
      })
      .collect();

    Injections { modes, tokens }
  }

  fn kind(&mut self, name: &'src str) -> SyntaxKind {
    *self.kinds.entry(name).or_insert_with(|| {
      let kind =
        SyntaxKind(u16::try_from(self.names.len()).unwrap_or(u16::MAX));
      self.names.push(name.into());
      kind
    })
  }

  fn kinds(&self) -> Vec<Kind> {
    self
      .grammar
      .kinds
      .iter()
      .map(|kind| Kind {
        builtins: kind
          .annotations
          .builtins()
          .map(|name| name.text.into())
          .collect(),
        exported: kind.annotations.has(AnnotationKind::Export),
        name: kind.name.text.into(),
        visibility: kind.visibility,
        warn_unused: kind.annotations.has(AnnotationKind::Unused),
      })
      .collect()
  }

  fn label(
    &self,
    rule: &Rule<'src>,
    alternative: &Alternative<'src>,
  ) -> SyntaxKind {
    self.kinds[alternative.node(rule).text]
  }

  fn language(self) -> Result<Language, Vec<Diagnostic>> {
    let grammar = self.grammar;

    let modes = self.modes();

    let scanner = Scanner::new(&self.patterns, &modes, grammar.modes.len() + 1)
      .map_err(|error| {
        vec![Diagnostic::new(
          format!("failed to build literal matcher: {error}"),
          0..0,
        )]
      })?;

    let productions = grammar
      .rules
      .iter()
      .map(|rule| self.production(rule))
      .collect();

    let scopes = self.scopes();

    Ok(Language {
      contextual: self.contextual().into_iter().collect(),
      embedded: BTreeMap::new(),
      entry: grammar.entry().map(|rule| self.rules[rule.name.text]),
      highlights: self.highlights(),
      immediates: self
        .immediates
        .iter()
        .map(|(name, immediate)| (self.kinds[name], *immediate))
        .collect(),
      imports: self.imports(),
      indent: grammar
        .indent
        .map_or(2, |width| width.text.parse::<usize>().unwrap()),
      injections: self.injections(),
      kinds: self.kinds(),
      layouts: grammar
        .layouts
        .iter()
        .map(|declaration| {
          (declaration.layout, self.kinds[declaration.name.text])
        })
        .collect(),
      modes,
      names: self.names,
      patterns: self.patterns,
      messages: HashMap::new(),
      points: self.points.into_inner(),
      productions,
      samples: OnceLock::new(),
      scanner,
      scopes,
      sites: self.sites.into_inner(),
      trivia: self.trivia.into_iter().map(|kind| (kind, ())).collect(),
    })
  }

  fn layouts(&mut self) {
    let grammar = self.grammar;

    for declaration in &grammar.layouts {
      self.kind(declaration.name.text);
    }
  }

  fn literals(&mut self) {
    let mut literals = Vec::new();

    for rule in &self.grammar.rules {
      rule.walk(&mut |expression| {
        if let Expression::Literal(token) = expression {
          literals.push(*token);
        }
      });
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
      .chain(self.grammar.modes.iter().map(|mode| mode.name.text))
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

  fn new(context: &'a Context<'_, 'src>) -> Self {
    let grammar = context.grammar();

    let anchors = grammar
      .annotations()
      .into_iter()
      .filter_map(|(_, annotation)| match annotation.directive()? {
        Directive::Def {
          field: Some(field), ..
        }
        | Directive::Ref {
          field: Some(field), ..
        } => Some(field.text),
        _ => None,
      })
      .collect();

    Self {
      anchors,
      grammar,
      immediates: HashMap::new(),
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
      points: RefCell::new(Vec::new()),
      rule: Cell::new(0),
      rules: grammar
        .rules
        .iter()
        .enumerate()
        .map(|(index, rule)| (rule.name.text, index))
        .collect(),
      sites: RefCell::new(Vec::new()),
      trivia: HashSet::new(),
    }
  }

  fn nodes(&mut self) {
    let grammar = self.grammar;

    for name in grammar.rules.iter().flat_map(Rule::nodes) {
      self.kind(name.text);
    }
  }

  fn operator(
    &self,
    rule: &Rule<'src>,
    alternative: &Alternative<'src>,
    continuation: &Sequences,
  ) -> Option<Operator> {
    let (fixity, precedence) = alternative.precedence()?;

    let elements = alternative.expression.elements();

    let operator = fixity.operator(elements, rule.name.text)?;

    let continuation = match fixity {
      Fixity::Postfix => continuation.clone(),
      Fixity::Left | Fixity::Prefix | Fixity::Right => {
        self.lookahead.first(elements.last()?)
      }
    };

    let point = self.point(PointKind::Operator, rule, alternative.range());

    let (prefixes, term) = self.sequence(rule, operator, &continuation);

    Some(Operator {
      branch: Branch {
        point,
        prefixes,
        term,
      },
      fixity,
      kind: self.label(rule, alternative),
      precedence,
    })
  }

  fn point(
    &self,
    kind: PointKind,
    rule: &Rule<'src>,
    range: Range<usize>,
  ) -> usize {
    let range = if range.start > range.end {
      rule.name.range()
    } else {
      range
    };

    let mut points = self.points.borrow_mut();

    points.push(Point {
      kind,
      range,
      rule: rule.name.text.into(),
    });

    points.len() - 1
  }

  fn prefixes(&self, sequences: &Sequences) -> Prefixes {
    sequences
      .iter()
      .map(|sequence| {
        sequence
          .as_slice()
          .iter()
          .map(|terminal| match self.lookahead.terminal(*terminal) {
            Terminal::End => None,
            Terminal::Immediate(name) => Some(self.immediates[name]),
            Terminal::Token(name) => Some(self.kinds[name]),
          })
          .collect()
      })
      .collect()
  }

  fn production(&self, rule: &Rule<'src>) -> Production {
    self.rule.set(self.rules[rule.name.text]);

    let site = self.site();

    let continuation = self.lookahead.continuation(rule);

    let (operators, branches) = rule
      .alternatives
      .iter()
      .partition::<Vec<&Alternative>, _>(|alternative| alternative.operator());

    let kind = (!rule.inline()).then(|| self.kinds[rule.name.text]);

    let (prefix, operators) = operators
      .into_iter()
      .filter_map(|alternative| self.operator(rule, alternative, &continuation))
      .partition::<Vec<Operator>, _>(|operator| {
        operator.fixity == Fixity::Prefix
      });

    let single = rule.alternatives.len() == 1;

    let branches = branches
      .into_iter()
      .map(|alternative| {
        let point = if single {
          self.point(PointKind::Rule, rule, rule.name.range())
        } else {
          self.point(PointKind::Alternative, rule, alternative.range())
        };

        (
          alternative
            .label
            .map_or(kind, |label| Some(self.kinds[label.text])),
          self.branch(rule, &alternative.expression, &continuation, point),
        )
      })
      .collect::<Vec<(Option<SyntaxKind>, Branch)>>();

    let dispatch = branches
      .iter()
      .map(|(_, branch)| &branch.prefixes)
      .chain(prefix.iter().map(|operator| &operator.branch.prefixes))
      .collect();

    let operator_dispatch = operators
      .iter()
      .map(|operator| &operator.branch.prefixes)
      .collect();

    Production {
      branches,
      dispatch,
      follow: self.prefixes(&continuation),
      kind,
      operator_dispatch,
      operators,
      prefix,
      site,
    }
  }

  fn repetition(
    &self,
    rule: &Rule<'src>,
    expression: &Expression<'src>,
    inner: &Expression<'src>,
    operator: &Token<'src>,
    continuation: &Sequences,
  ) -> Term {
    let repeat = self.lookahead.repeat(expression, continuation);

    let kind = if operator.kind == TokenKind::Question {
      PointKind::Optional
    } else {
      PointKind::Repetition
    };

    let point = self.point(kind, rule, expression.range());

    let enter =
      self.prefixes(&Lookahead::concat(&self.lookahead.first(inner), &repeat));

    let exit = self.prefixes(continuation);

    Term::Repetition(Repetition {
      dispatch: [&enter, &exit].into_iter().collect(),
      enter,
      exit,
      operator: operator.kind,
      point,
      site: self.site(),
      term: Box::new(self.term(rule, inner, &repeat)),
    })
  }

  fn scopes(&self) -> KindMap<()> {
    self
      .grammar
      .rules
      .iter()
      .filter(|rule| rule.annotations.has(AnnotationKind::Scope))
      .flat_map(Rule::nodes)
      .map(|name| (self.kinds[name.text], ()))
      .collect()
  }

  fn sequence(
    &self,
    rule: &Rule<'src>,
    expressions: &[Expression<'src>],
    continuation: &Sequences,
  ) -> (Prefixes, Term) {
    let (first, continuations) =
      self.lookahead.sequence(expressions, continuation);

    (
      self.prefixes(&first),
      Term::Sequence(
        expressions
          .iter()
          .zip(&continuations)
          .map(|(expression, continuation)| {
            self.term(rule, expression, continuation)
          })
          .collect(),
      ),
    )
  }

  fn site(&self) -> usize {
    let mut sites = self.sites.borrow_mut();

    sites.push(self.grammar.rules[self.rule.get()].name.text.to_owned());

    sites.len() - 1
  }

  fn term(
    &self,
    rule: &Rule<'src>,
    expression: &Expression<'src>,
    continuation: &Sequences,
  ) -> Term {
    match expression {
      Expression::Annotated {
        annotations,
        expression: inner,
      } => self.annotated(rule, annotations, inner, continuation),
      Expression::Field {
        expression: inner,
        name,
      } => self.field(rule, *name, inner, continuation),
      Expression::Eof(_) => Term::Eof { site: self.site() },
      Expression::Literal(token) => Term::Token {
        kind: self.kinds[token.text],
        site: self.site(),
      },
      Expression::Name(token) => match self.rules.get(token.text) {
        Some(&index) => Term::Rule(index),
        None => Term::Token {
          kind: self.kinds[token.text],
          site: self.site(),
        },
      },
      Expression::Choice(expressions) => {
        self.choice(rule, expressions, continuation)
      }
      Expression::Repetition {
        expression: inner,
        operator,
      } => self.repetition(rule, expression, inner, operator, continuation),
      Expression::Sequence(expressions) => {
        self.sequence(rule, expressions, continuation).1
      }
    }
  }

  fn tokens(&mut self) -> Result<(), Vec<Diagnostic>> {
    let grammar = self.grammar;

    for token in &grammar.tokens {
      let regex = TokenRegex::new(token.regex.contents()).map_err(|error| {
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
