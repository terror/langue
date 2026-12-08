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
  tasks: Vec<Task<'a>>,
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

  fn candidates(
    &self,
    kind: Option<SyntaxKind>,
  ) -> impl Iterator<Item = Option<SyntaxKind>> + Clone {
    iter::once(kind).chain(
      kind
        .and_then(|kind| self.language.contextual(kind))
        .map(Some),
    )
  }

  fn choose<'b>(
    &mut self,
    options: &(impl Iterator<Item = &'b Prefixes> + Clone),
  ) -> Option<usize> {
    self.complete(options.clone().flat_map(Prefixes::firsts).flatten());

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

  fn descend(&mut self) -> bool {
    if self.aborted {
      return false;
    }

    if self.depth == MAX_DEPTH {
      self.trivia();

      self.errors.push(Diagnostic::new(
        "maximum nesting depth exceeded",
        self.found(),
      ));

      self.aborted = true;

      self.rest();

      return false;
    }

    self.depth += 1;

    true
  }

  fn error(&mut self, expected: &str) {
    if !self.reportable() {
      return;
    }

    let found = match self.peek() {
      Some(lexeme) => format!("`{}`", &self.text[lexeme.range.clone()]),
      None => "end of file".into(),
    };

    self.errors.push(Diagnostic::new(
      format!("expected {expected}, found {found}"),
      self.found(),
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

  fn nth(&self, n: usize) -> Option<SyntaxKind> {
    self.lexemes[self.position..]
      .iter()
      .filter(|lexeme| !self.language.trivia(lexeme.kind))
      .nth(n)
      .map(|lexeme| lexeme.kind)
  }

  fn operator(
    &self,
    production: &'a Production,
    min: u64,
  ) -> Option<&'a Operator> {
    let operators = production
      .operators
      .iter()
      .filter(|operator| u64::from(operator.precedence) >= min);

    let index = self
      .select(&operators.clone().map(|operator| &operator.branch.prefixes))?;

    operators.clone().nth(index)
  }

  fn operators(
    &mut self,
    production: &'a Production,
    checkpoint: Checkpoint,
    min: u64,
  ) {
    let Some(operator) = self.operator(production, min) else {
      return;
    };

    self.builder.start_node_at(checkpoint, operator.kind.into());

    self.tasks.push(Task::Operators {
      checkpoint,
      min,
      production,
    });

    self.tasks.push(Task::Finish);

    match operator.fixity {
      Fixity::Left => self.tasks.push(Task::Operand {
        min: u64::from(operator.precedence) + 1,
        production,
      }),
      Fixity::Right => self.tasks.push(Task::Operand {
        min: u64::from(operator.precedence),
        production,
      }),
      Fixity::Postfix | Fixity::Prefix => {}
    }

    self.tasks.push(Task::Term(&operator.branch.term));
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
      tasks: Vec::new(),
      text,
    };

    interpreter.builder.start_node(SyntaxKind::ROOT.into());

    if let Some(entry) = language.entry {
      interpreter.rule(entry);
    }

    while let Some(task) = interpreter.tasks.pop() {
      interpreter.step(task);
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

    self.tasks.push(Task::Operators {
      checkpoint,
      min,
      production,
    });

    let options = production
      .branches
      .iter()
      .map(|(_, branch)| &branch.prefixes)
      .chain(
        production
          .prefix
          .iter()
          .map(|operator| &operator.branch.prefixes),
      );

    let choice = if production.branches.len() + production.prefix.len() == 1 {
      Some(0)
    } else {
      self.choose(&options)
    };

    match choice {
      Some(index) if index < production.branches.len() => {
        let (kind, branch) = &production.branches[index];

        if let Some(kind) = kind {
          self.builder.start_node((*kind).into());
          self.tasks.push(Task::Finish);
        }

        self.tasks.push(Task::Term(&branch.term));
      }
      Some(index) => {
        let operator = &production.prefix[index - production.branches.len()];

        self.builder.start_node(operator.kind.into());

        self.tasks.push(Task::Finish);

        self.tasks.push(Task::Operand {
          min: u64::from(operator.precedence),
          production,
        });

        self.tasks.push(Task::Term(&operator.branch.term));
      }
      None => {
        if let Some(kind) = production.kind {
          self.builder.start_node(kind.into());
        }

        self.recover(options);

        if production.kind.is_some() {
          self.builder.finish_node();
        }
      }
    }
  }

  fn recover<'b>(&mut self, options: impl Iterator<Item = &'b Prefixes>) {
    if self.reportable() {
      let expected = self.expected(options);
      self.error(&expected);
    }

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

  fn repetition(&mut self, repetition: &'a Repetition) {
    let options = [&repetition.enter, &repetition.exit];

    match self.choose(&options.into_iter()) {
      Some(0) => {
        self.tasks.push(Task::Iteration {
          repetition,
          start: self.position,
        });

        self.tasks.push(Task::Term(&repetition.term));
      }
      None
        if repetition.operator != TokenKind::Question && !self.recovering() =>
      {
        self.recover(options.into_iter());
        self.tasks.push(Task::Repetition(repetition));
      }
      _ => {}
    }
  }

  fn reportable(&self) -> bool {
    !self.aborted
      && self
        .errors
        .last()
        .is_none_or(|error| error.range != self.found())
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
    if !self.descend() {
      return;
    }

    let production = &self.language.productions[index];

    self.recovery.push(&production.follow);

    self.tasks.push(Task::Return);

    self.production(production, 0);
  }

  fn select<'b>(
    &self,
    options: &(impl Iterator<Item = &'b Prefixes> + Clone),
  ) -> Option<usize> {
    let firsts = self.candidates(self.nth(0));

    let fallback = firsts.clone().find_map(|first| {
      options.clone().position(|prefixes| prefixes.begins(first))
    })?;

    let seconds = self.candidates(self.nth(1));

    firsts
      .clone()
      .find_map(|first| {
        options.clone().position(|prefixes| {
          prefixes.begins(first)
            && seconds
              .clone()
              .any(|second| prefixes.matches(first, second))
        })
      })
      .or(Some(fallback))
  }

  fn step(&mut self, task: Task<'a>) {
    match task {
      Task::Ascend => self.depth -= 1,
      Task::Bind { binding, start } => {
        if self.position > start {
          self.bindings.insert(
            self.lexemes[self.position - 1].range.start,
            binding.clone(),
          );
        }
      }
      Task::Finish => self.builder.finish_node(),
      Task::Iteration { repetition, start } => {
        if repetition.operator != TokenKind::Question && self.position > start {
          self.tasks.push(Task::Repetition(repetition));
        }
      }
      Task::Operand { min, production } => {
        if self.descend() {
          self.tasks.push(Task::Ascend);
          self.production(production, min);
        }
      }
      Task::Operators {
        checkpoint,
        min,
        production,
      } => self.operators(production, checkpoint, min),
      Task::Repetition(repetition) => self.repetition(repetition),
      Task::Return => {
        self.recovery.pop();
        self.depth -= 1;
      }
      Task::Term(term) => self.term(term),
    }
  }

  fn term(&mut self, term: &'a Term) {
    match term {
      Term::Bind { binding, term } => {
        self.tasks.push(Task::Bind {
          binding,
          start: self.position,
        });

        self.tasks.push(Task::Term(term));
      }
      Term::Choice(branches) => {
        let options = branches.iter().map(|branch| &branch.prefixes);

        if let Some(index) = self.choose(&options) {
          self.tasks.push(Task::Term(&branches[index].term));
        } else {
          self.recover(options);
        }
      }
      Term::Eof => {
        if self.nth(0).is_some() {
          self.error("end of file");
        }
      }
      Term::Repetition(repetition) => {
        self.tasks.push(Task::Repetition(repetition));

        if repetition.operator == TokenKind::Plus {
          self.tasks.push(Task::Term(&repetition.term));
        }
      }
      Term::Rule(index) => self.rule(*index),
      Term::Sequence(terms) => {
        self.tasks.extend(terms.iter().rev().map(Task::Term));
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
