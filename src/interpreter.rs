use super::*;

const MAX_DEPTH: usize = 256;

pub(crate) struct Interpreter<'a> {
  aborted: bool,
  bindings: HashMap<usize, Binding>,
  builder: GreenNodeBuilder<'static>,
  completions: BTreeSet<SyntaxKind>,
  depth: usize,
  errors: Vec<Diagnostic>,
  language: &'a Language,
  lexemes: Vec<Lexeme>,
  position: usize,
  recovery: Vec<&'a Prefixes>,
  text: &'a str,
}

impl<'a> Interpreter<'a> {
  fn advance(&mut self, kind: Option<SyntaxKind>) {
    self.trivia();

    if let Some(lexeme) = self.lexemes.get(self.position).cloned() {
      self
        .builder
        .token(kind.unwrap_or(lexeme.kind).into(), &self.text[lexeme.range]);
      self.position += 1;
    }
  }

  fn candidates(&self, kind: Option<SyntaxKind>) -> Vec<Option<SyntaxKind>> {
    iter::once(kind)
      .chain(
        kind
          .and_then(|kind| self.language.contextual(kind))
          .map(Some),
      )
      .collect()
  }

  fn choose(&mut self, options: &[&Prefixes]) -> Option<usize> {
    self.complete(
      options
        .iter()
        .flat_map(|prefixes| prefixes.firsts())
        .flatten(),
    );

    self.select(options)
  }

  fn complete(&mut self, kinds: impl IntoIterator<Item = SyntaxKind>) {
    let end = self.text.len();

    if !self.aborted
      && self.nth(0).is_none()
      && self
        .errors
        .last()
        .is_none_or(|error| error.range.start < end)
    {
      self.completions.extend(kinds);
    }
  }

  fn error(&mut self, expected: &str) {
    if self.aborted {
      return;
    }

    let found = match self.peek() {
      Some(lexeme) => format!("`{}`", &self.text[lexeme.range.clone()]),
      None => "end of file".into(),
    };

    let range = self.found();

    if self.errors.last().is_some_and(|error| error.range == range) {
      return;
    }

    self.errors.push(Diagnostic::new(
      format!("expected {expected}, found {found}"),
      range,
    ));
  }

  fn expected<'b>(
    &self,
    prefixes: impl Iterator<Item = &'b Prefixes>,
  ) -> String {
    let kinds = prefixes
      .flat_map(Prefixes::firsts)
      .collect::<BTreeSet<Option<SyntaxKind>>>();

    let expected = kinds
      .iter()
      .flatten()
      .map(|kind| format!("`{}`", self.language.name(*kind)))
      .chain(kinds.contains(&None).then(|| "end of file".into()))
      .collect::<Vec<String>>();

    match expected.as_slice() {
      [expected] => expected.clone(),
      expected => format!("one of {}", expected.join(", ")),
    }
  }

  fn found(&self) -> Range<usize> {
    let end = self.text.len();
    self.peek().map_or(end..end, |lexeme| lexeme.range.clone())
  }

  fn nest(&mut self, f: impl FnOnce(&mut Self)) {
    if self.aborted {
      return;
    }

    if self.depth == MAX_DEPTH {
      self.trivia();

      self.errors.push(Diagnostic::new(
        "maximum nesting depth exceeded",
        self.found(),
      ));

      self.aborted = true;

      self.rest();

      return;
    }

    self.depth += 1;

    f(self);

    self.depth -= 1;
  }

  fn node(&mut self, kind: Option<SyntaxKind>, f: impl FnOnce(&mut Self)) {
    if let Some(kind) = kind {
      self.builder.start_node(kind.into());
    }

    f(self);

    if kind.is_some() {
      self.builder.finish_node();
    }
  }

  fn nth(&self, n: usize) -> Option<SyntaxKind> {
    self.lexemes[self.position..]
      .iter()
      .filter(|lexeme| !self.language.trivia(lexeme.kind))
      .nth(n)
      .map(|lexeme| lexeme.kind)
  }

  pub(crate) fn parse(
    language: &'a Language,
    text: &'a str,
    lexemes: Vec<Lexeme>,
  ) -> Parse {
    let mut interpreter = Self {
      aborted: false,
      depth: 0,
      bindings: HashMap::new(),
      builder: GreenNodeBuilder::new(),
      errors: Vec::new(),
      completions: BTreeSet::new(),
      language,
      lexemes,
      position: 0,
      recovery: Vec::new(),
      text,
    };

    interpreter.builder.start_node(SyntaxKind::ROOT.into());

    if let Some(entry) = language.entry {
      interpreter.rule(entry);
    }

    interpreter.trivia();

    if interpreter.peek().is_some() {
      interpreter.error("end of file");
      interpreter.rest();
    }

    interpreter.builder.finish_node();

    Parse {
      bindings: interpreter.bindings,
      errors: interpreter.errors,
      completions: interpreter.completions,
      green: interpreter.builder.finish(),
      lexemes: interpreter.lexemes,
    }
  }

  fn peek(&self) -> Option<&Lexeme> {
    self.lexemes[self.position..]
      .iter()
      .find(|lexeme| !self.language.trivia(lexeme.kind))
  }

  fn production(&mut self, production: &'a Production, min: u64) {
    self.trivia();

    let checkpoint = self.builder.checkpoint();

    let prefix = production
      .operators
      .iter()
      .filter(|operator| operator.fixity == Fixity::Prefix)
      .collect::<Vec<&Operator>>();

    let options = production
      .branches
      .iter()
      .map(|(_, branch)| &branch.prefixes)
      .chain(prefix.iter().map(|operator| &operator.branch.prefixes))
      .collect::<Vec<&Prefixes>>();

    let choice = if options.len() == 1 {
      Some(0)
    } else {
      self.choose(&options)
    };

    match choice {
      Some(index) if index < production.branches.len() => {
        let (kind, branch) = &production.branches[index];
        self.node(*kind, |interpreter| interpreter.term(&branch.term));
      }
      Some(index) => {
        let operator = prefix[index - production.branches.len()];
        self.builder.start_node(operator.kind.into());
        self.term(&operator.branch.term);
        self.nest(|interpreter| {
          interpreter.production(production, u64::from(operator.precedence));
        });
        self.builder.finish_node();
      }
      None => {
        self.node(production.kind, |interpreter| {
          let expected = interpreter.expected(options.into_iter());
          interpreter.recover(&expected);
        });
      }
    }

    let operators = production
      .operators
      .iter()
      .filter(|operator| {
        operator.fixity != Fixity::Prefix
          && u64::from(operator.precedence) >= min
      })
      .collect::<Vec<&Operator>>();

    let options = operators
      .iter()
      .map(|operator| &operator.branch.prefixes)
      .collect::<Vec<&Prefixes>>();

    while let Some(index) = self.select(&options) {
      let operator = operators[index];

      self.builder.start_node_at(checkpoint, operator.kind.into());
      self.term(&operator.branch.term);

      match operator.fixity {
        Fixity::Left => self.nest(|interpreter| {
          interpreter
            .production(production, u64::from(operator.precedence) + 1);
        }),
        Fixity::Right => self.nest(|interpreter| {
          interpreter.production(production, u64::from(operator.precedence));
        }),
        Fixity::Postfix | Fixity::Prefix => {}
      }

      self.builder.finish_node();
    }
  }

  fn recover(&mut self, expected: &str) {
    self.error(expected);

    if !self.recovering() {
      self.trivia();
      self.builder.start_node(SyntaxKind::ERROR.into());
      self.advance(None);
      self.builder.finish_node();
    }
  }

  fn recovering(&self) -> bool {
    let first = self.nth(0);

    first.is_none() || self.recovery.iter().any(|follow| follow.begins(first))
  }

  fn rest(&mut self) {
    self.builder.start_node(SyntaxKind::ERROR.into());

    while let Some(lexeme) = self.lexemes.get(self.position).cloned() {
      self.token(&lexeme);
      self.position += 1;
    }

    self.builder.finish_node();
  }

  fn rule(&mut self, index: usize) {
    let production = &self.language.productions[index];

    self.nest(|interpreter| {
      interpreter.recovery.push(&production.follow);
      interpreter.production(production, 0);
      interpreter.recovery.pop();
    });
  }

  fn select(&self, options: &[&Prefixes]) -> Option<usize> {
    let first = self.nth(0);

    let firsts = self.candidates(first);

    let seconds = self.candidates(self.nth(1));

    firsts
      .iter()
      .find_map(|&first| {
        options.iter().position(|prefixes| {
          prefixes.begins(first)
            && seconds
              .iter()
              .any(|&second| prefixes.matches(first, second))
        })
      })
      .or_else(|| {
        firsts.iter().find_map(|&first| {
          options.iter().position(|prefixes| prefixes.begins(first))
        })
      })
  }

  fn term(&mut self, term: &'a Term) {
    match term {
      Term::Bind { binding, term } => {
        let start = self.position;

        self.term(term);

        if self.position > start {
          self.bindings.insert(
            self.lexemes[self.position - 1].range.start,
            binding.clone(),
          );
        }
      }
      Term::Choice(branches) => {
        let options = branches
          .iter()
          .map(|branch| &branch.prefixes)
          .collect::<Vec<&Prefixes>>();

        if let Some(index) = self.choose(&options) {
          self.term(&branches[index].term);
        } else {
          let expected = self.expected(options.into_iter());
          self.recover(&expected);
        }
      }
      Term::Eof => {
        if self.nth(0).is_some() {
          self.error("end of file");
        }
      }
      Term::Repetition {
        enter,
        exit,
        operator,
        term,
      } => {
        if *operator == TokenKind::Plus {
          self.term(term);
        }

        loop {
          match self.choose(&[enter, exit]) {
            Some(0) => {
              let start = self.position;

              self.term(term);

              if *operator == TokenKind::Question || self.position == start {
                break;
              }
            }
            None if *operator != TokenKind::Question && !self.recovering() => {
              let expected = self.expected([enter, exit].into_iter());
              self.recover(&expected);
            }
            _ => break,
          }
        }
      }
      Term::Rule(index) => self.rule(*index),
      Term::Sequence(terms) => {
        for term in terms {
          self.term(term);
        }
      }
      Term::Token(kind) => {
        self.complete([*kind]);

        if self
          .nth(0)
          .is_some_and(|first| self.language.accepts(first, *kind))
        {
          self.advance(Some(*kind));
        } else {
          self.error(&format!("`{}`", self.language.name(*kind)));
        }
      }
    }
  }

  fn token(&mut self, lexeme: &Lexeme) {
    self
      .builder
      .token(lexeme.kind.into(), &self.text[lexeme.range.clone()]);
  }

  fn trivia(&mut self) {
    while let Some(lexeme) = self.lexemes.get(self.position).cloned()
      && self.language.trivia(lexeme.kind)
    {
      self.token(&lexeme);
      self.position += 1;
    }
  }
}
