use super::*;

pub(crate) const MAX_DEPTH: usize = 1024;

pub(crate) struct Interpreter<'a, T: Trace> {
  aborted: bool,
  bindings: Vec<(usize, Binding)>,
  builder: Builder,
  completion_bindings: Vec<Binding>,
  completions: BTreeSet<SyntaxKind>,
  erred: bool,
  errors: Vec<Diagnostic>,
  follow: Option<&'a Prefixes>,
  labels: Vec<(String, Range<usize>)>,
  language: &'a Language,
  lexemes: Vec<Lexeme>,
  missing_indents: usize,
  position: usize,
  premature: bool,
  recovery: Vec<&'a Prefixes>,
  site: Option<usize>,
  stray_indents: usize,
  tasks: Vec<Task<'a>>,
  text: &'a str,
  trace: T,
  types: Vec<Range<usize>>,
}

impl<'a> Interpreter<'a, ()> {
  pub(crate) fn detached(
    language: &'a Language,
    lexemes: Vec<Lexeme>,
    entry: Option<usize>,
  ) -> Self {
    Self::new(language, "", lexemes, entry, Builder::silent(), ())
  }
}

impl<'a, T: Trace> Interpreter<'a, T> {
  pub(crate) fn accepts(mut self) -> bool {
    while !self.premature
      && self.position < self.lexemes.len()
      && let Some(task) = self.tasks.pop()
    {
      self.step(task);
    }

    if self.premature {
      return false;
    }

    self.end();

    !self.premature && !self.aborted
  }

  fn adjacent(&self, index: usize) -> bool {
    index == 0 || !self.language.trivia(self.lexemes[index - 1].kind)
  }

  fn advance(&mut self, kind: Option<SyntaxKind>) {
    self.trivia();

    if let Some(lexeme) = self.lexemes.get(self.position).cloned() {
      self
        .builder
        .token(kind.unwrap_or(lexeme.kind), self.slice(&lexeme));
      self.position += 1;
    }
  }

  fn candidates(
    &self,
    n: usize,
  ) -> impl Iterator<Item = Option<SyntaxKind>> + Clone + use<'a, T> {
    let kind = self.nth(n);

    iter::once(kind).chain(
      kind
        .and_then(|kind| self.language.contextual(kind))
        .map(Some),
    )
  }

  fn choose<'b>(
    &mut self,
    dispatch: &Dispatch,
    options: &(impl Iterator<Item = &'b Prefixes> + Clone),
  ) -> Option<usize> {
    self.complete(options.clone().flat_map(Prefixes::firsts).flatten());

    self
      .select(dispatch, options, |_| true)
      .or_else(|| self.hole(options))
  }

  fn complete(&mut self, kinds: impl IntoIterator<Item = SyntaxKind>) {
    if self.completing() {
      self.completions.extend(
        kinds
          .into_iter()
          .map(|kind| self.language.immediates.base(kind)),
      );
    }
  }

  pub(crate) fn completes(mut self) -> bool {
    self.run(usize::MAX);

    self.end();

    !self.erred && !self.aborted
  }

  fn completing(&self) -> bool {
    let end = self.text.len();

    !self.aborted
      && self.nth(0).is_none()
      && self
        .errors
        .last()
        .is_none_or(|error| error.range.start < end)
  }

  fn describe(&self, lexeme: &Lexeme) -> String {
    if lexeme.range.is_empty() {
      return format!("`{}`", self.language.name(lexeme.kind));
    }

    let text = self.slice(lexeme);

    if !self.language.named(lexeme.kind) {
      return format!("`{text}`");
    }

    format!("`{}` `{text}`", self.language.name(lexeme.kind))
  }

  fn ellipsis(&self) -> bool {
    self.nth(0) == Some(SyntaxKind::ELLIPSIS)
  }

  fn end(&mut self) {
    self.trivia();

    if self.peek().is_some() {
      self.error("end of file", None, None);
      self.rest();
    }
  }

  fn ending(
    &self,
  ) -> impl Iterator<Item = Option<SyntaxKind>> + Clone + use<'a, T> {
    self
      .follow
      .filter(|_| self.significant(1).is_none())
      .into_iter()
      .flat_map(Prefixes::firsts)
  }

  fn error(
    &mut self,
    expected: &str,
    kind: Option<SyntaxKind>,
    site: Option<usize>,
  ) {
    self.erred = true;

    if self.peek().is_some() {
      self.premature = true;
    }

    if !self.reportable() {
      return;
    }

    let custom = site.and_then(|site| self.language.messages.get(&site));

    let message = if let Some(message) = custom {
      message.clone()
    } else if let Some(message) = self.layout_error(kind) {
      message.into()
    } else {
      let found = match self.peek() {
        Some(lexeme) => self.describe(lexeme),
        None => "end of file".into(),
      };

      format!("expected {expected}, found {found}")
    };

    if self.errors.is_empty() {
      self.site = site;
    }

    self.errors.push(Diagnostic::new(message, self.found()));
  }

  pub(crate) fn errors(mut self) -> Vec<Diagnostic> {
    self.run(usize::MAX);

    self.end();

    self.errors
  }

  fn expected<'b>(
    &self,
    prefixes: impl Iterator<Item = &'b Prefixes>,
  ) -> String {
    let kinds = prefixes
      .flat_map(Prefixes::firsts)
      .map(|kind| kind.map(|kind| self.language.immediates.base(kind)))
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

  pub(crate) fn extended(
    &self,
    lexemes: impl Iterator<Item = Lexeme>,
  ) -> Interpreter<'a, ()> {
    self.fork("", self.lexemes.iter().cloned().chain(lexemes).collect())
  }

  fn fills(&self, production: &Production) -> bool {
    if !matches!(
      self.lexemes.get(self.position).map(|lexeme| lexeme.kind),
      Some(SyntaxKind::HOLE | SyntaxKind::ELLIPSIS)
    ) {
      return false;
    }

    let node = production.kind.is_some()
      || production.branches.iter().all(|(kind, _)| kind.is_some());

    let second = self.nth(1);

    node && (second.is_none() || production.follow.begins(second))
  }

  fn fits(&mut self, depth: usize) -> bool {
    if self.aborted {
      return false;
    }

    if depth <= MAX_DEPTH {
      return true;
    }

    self.trivia();

    self.errors.push(Diagnostic::new(
      "maximum nesting depth exceeded",
      self.found(),
    ));

    self.aborted = true;

    self.rest();

    false
  }

  pub(crate) fn fork<'b>(
    &self,
    text: &'b str,
    lexemes: Vec<Lexeme>,
  ) -> Interpreter<'b, ()>
  where
    'a: 'b,
  {
    Interpreter {
      aborted: self.aborted,
      bindings: Vec::new(),
      builder: self.builder.fork(),
      completion_bindings: Vec::new(),
      completions: BTreeSet::new(),
      erred: false,
      errors: self.errors.clone(),
      follow: self.follow,
      labels: Vec::new(),
      language: self.language,
      lexemes,
      missing_indents: self.missing_indents,
      position: self.position,
      premature: false,
      recovery: self.recovery.clone(),
      site: self.site,
      stray_indents: self.stray_indents,
      tasks: self.tasks.clone(),
      text,
      trace: (),
      types: Vec::new(),
    }
  }

  fn found(&self) -> Range<usize> {
    let end = self.text.len();
    self.peek().map_or(end..end, |lexeme| lexeme.range.clone())
  }

  fn hole<'b>(
    &self,
    options: &(impl Iterator<Item = &'b Prefixes> + Clone),
  ) -> Option<usize> {
    if self.nth(0) != Some(SyntaxKind::HOLE) {
      return None;
    }

    let seconds = self.immediates(1).chain(self.ending());

    let begins =
      |prefixes: &Prefixes| prefixes.firsts().any(|first| first.is_some());

    let continues = |prefixes: &Prefixes| {
      prefixes.firsts().flatten().any(|first| {
        seconds
          .clone()
          .any(|second| prefixes.matches(Some(first), second))
      })
    };

    options
      .clone()
      .position(|prefixes| begins(prefixes) && continues(prefixes))
      .or_else(|| options.clone().position(begins))
  }

  fn immediates(
    &self,
    n: usize,
  ) -> impl Iterator<Item = Option<SyntaxKind>> + Clone + use<'a, T> {
    let index = self.significant(n);

    let kind = index.map(|index| self.lexemes[index].kind);

    let contextual = kind.and_then(|kind| self.language.contextual(kind));

    let immediate = |kind: Option<SyntaxKind>| {
      kind
        .filter(|_| index.is_some_and(|index| self.adjacent(index)))
        .and_then(|kind| self.language.immediates.immediate(kind))
    };

    [immediate(kind), immediate(contextual)]
      .into_iter()
      .flatten()
      .map(Some)
      .chain(iter::once(kind))
      .chain(contextual.map(Some))
  }

  fn layout_error(&self, expected: Option<SyntaxKind>) -> Option<&'static str> {
    let found = self.peek();

    if let Some(lexeme) = found
      && lexeme.kind == SyntaxKind::ERROR_TOKEN
      && lexeme.range.is_empty()
    {
      return Some(
        if self
          .text
          .get(lexeme.range.start..)
          .unwrap_or_default()
          .starts_with(char::is_whitespace)
        {
          "inconsistent use of tabs and spaces in indentation"
        } else {
          "unindent does not match any outer indentation level"
        },
      );
    }

    if expected.and_then(|kind| self.language.layout(kind))
      == Some(Layout::Indent)
    {
      return Some("expected an indented block");
    }

    if found.and_then(|lexeme| self.language.layout(lexeme.kind))
      == Some(Layout::Indent)
    {
      return Some("unexpected indent");
    }

    None
  }

  fn leading_bindings(&mut self, term: &'a Term, rules: &mut HashSet<usize>) {
    match term {
      Term::Bind { binding, .. } => {
        self.completion_bindings.push(binding.clone());
      }
      Term::Choice { branches, .. } => {
        for branch in branches {
          self.leading_bindings(&branch.term, rules);
        }
      }
      Term::Eof { .. } | Term::Token { .. } => {}
      Term::Label { term, .. } | Term::Type(term) => {
        self.leading_bindings(term, rules);
      }
      Term::Repetition(repetition) => {
        self.leading_bindings(&repetition.term, rules);
      }
      Term::Rule(index) => {
        if rules.insert(*index) {
          for (_, branch) in &self.language.productions[*index].branches {
            self.leading_bindings(&branch.term, rules);
          }
        }
      }
      Term::Sequence(terms) => {
        if let Some(first) = terms.first() {
          self.leading_bindings(first, rules);
        }
      }
    }
  }

  pub(crate) fn lexemes(&self) -> &[Lexeme] {
    &self.lexemes
  }

  pub(crate) fn new(
    language: &'a Language,
    text: &'a str,
    lexemes: Vec<Lexeme>,
    entry: Option<usize>,
    builder: Builder,
    trace: T,
  ) -> Self {
    let mut interpreter = Self {
      aborted: false,
      bindings: Vec::new(),
      builder,
      errors: Vec::new(),
      follow: entry.map(|entry| &language.productions[entry].follow),
      completion_bindings: Vec::new(),
      completions: BTreeSet::new(),
      erred: false,
      labels: Vec::new(),
      language,
      lexemes,
      missing_indents: 0,
      position: 0,
      premature: false,
      recovery: Vec::new(),
      site: None,
      stray_indents: 0,
      tasks: Vec::new(),
      text,
      trace,
      types: Vec::new(),
    };

    interpreter.builder.start_node(SyntaxKind::ROOT);

    if let Some(entry) = entry {
      interpreter.rule(entry);
    }

    interpreter
  }

  fn nth(&self, n: usize) -> Option<SyntaxKind> {
    self.significant(n).map(|index| self.lexemes[index].kind)
  }

  fn operator(
    &self,
    production: &'a Production,
    min: u64,
  ) -> Option<&'a Operator> {
    let index = self.select(
      &production.operator_dispatch,
      &production
        .operators
        .iter()
        .map(|operator| &operator.branch.prefixes),
      |index| u64::from(production.operators[index].precedence) >= min,
    )?;

    production.operators.get(index)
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

    self.trace.hit(operator.branch.point);

    if !self.fits(self.builder.depth(Some(checkpoint))) {
      return;
    }

    self.builder.start_node_at(checkpoint, operator.kind);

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
    entry: Option<usize>,
    trace: T,
  ) -> (Parse, T) {
    let mut interpreter =
      Self::new(language, text, lexemes, entry, Builder::default(), trace);

    while let Some(task) = interpreter.tasks.pop() {
      interpreter.step(task);
    }

    interpreter.end();

    interpreter.builder.finish_node();

    let parse = Parse {
      bindings: interpreter.bindings,
      completion_bindings: interpreter.completion_bindings,
      errors: interpreter.errors,
      completions: interpreter.completions,
      green: interpreter.builder.finish(),
      labels: interpreter.labels,
      lexemes: interpreter.lexemes,
      lookahead: Vec::new(),
      site: interpreter.site,
      types: interpreter.types,
    };

    (parse, interpreter.trace)
  }

  fn peek(&self) -> Option<&Lexeme> {
    self.lexemes[self.position..]
      .iter()
      .find(|lexeme| !self.language.trivia(lexeme.kind))
  }

  fn pick<'b, F, S>(
    dispatch: &Dispatch,
    options: &(impl Iterator<Item = &'b Prefixes> + Clone),
    admit: impl Fn(usize) -> bool + Copy,
    firsts: &F,
    seconds: impl FnOnce() -> S,
  ) -> Option<usize>
  where
    F: Iterator<Item = Option<SyntaxKind>> + Clone,
    S: Iterator<Item = Option<SyntaxKind>> + Clone,
  {
    let mut beginning = firsts.clone().flat_map(|first| {
      dispatch
        .get(first)
        .iter()
        .copied()
        .filter(move |index| admit(*index))
    });

    let fallback = beginning.next()?;

    if beginning.next().is_none() {
      return Some(fallback);
    }

    let seconds = seconds();

    firsts
      .clone()
      .find_map(|first| {
        dispatch
          .get(first)
          .iter()
          .copied()
          .filter(|index| admit(*index))
          .find(|index| {
            options.clone().nth(*index).is_some_and(|prefixes| {
              seconds
                .clone()
                .any(|second| prefixes.matches(first, second))
            })
          })
      })
      .or(Some(fallback))
  }

  fn production(&mut self, production: &'a Production, min: u64) {
    self.trivia();

    let checkpoint = self.builder.checkpoint();

    self.tasks.push(Task::Operators {
      checkpoint,
      min,
      production,
    });

    if self.fills(production) {
      self.advance(None);
      return;
    }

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
      self.choose(&production.dispatch, &options)
    };

    match choice {
      Some(index) if index < production.branches.len() => {
        let (kind, branch) = &production.branches[index];

        self.trace.hit(branch.point);

        if let Some(kind) = kind {
          if !self.start(*kind) {
            return;
          }

          self.tasks.push(Task::Finish);
        }

        self.tasks.push(Task::Term(&branch.term));
      }
      Some(index) => {
        let operator = &production.prefix[index - production.branches.len()];

        self.trace.hit(operator.branch.point);

        if !self.start(operator.kind) {
          return;
        }

        self.tasks.push(Task::Finish);

        self.tasks.push(Task::Operand {
          min: u64::from(operator.precedence),
          production,
        });

        self.tasks.push(Task::Term(&operator.branch.term));
      }
      None => {
        let started = production.kind.is_some_and(|kind| self.start(kind));

        self.recover(options, production.site);

        if started {
          self.builder.finish_node();
        }
      }
    }
  }

  pub(crate) fn push(&mut self, lexeme: Lexeme) {
    self.lexemes.push(lexeme);
  }

  pub(crate) fn rebase(&mut self) {
    let cut = self.position.saturating_sub(1);

    self.lexemes.drain(..cut);

    self.position -= cut;

    for task in &mut self.tasks {
      if let Task::Bind { start, .. }
      | Task::Iteration { start, .. }
      | Task::Label { start, .. }
      | Task::Type { start } = task
      {
        *start = start.saturating_sub(cut);
      }
    }
  }

  fn recover<'b>(
    &mut self,
    options: impl Iterator<Item = &'b Prefixes>,
    site: usize,
  ) {
    self.erred = true;

    if self.peek().is_some() {
      self.premature = true;
    }

    let layout = self.nth(0).and_then(|kind| self.language.layout(kind));

    if layout == Some(Layout::Dedent) && self.stray_indents > 0 {
      self.stray_indents -= 1;
      self.trivia();
      self.builder.start_node(SyntaxKind::ERROR);
      self.advance(None);
      self.builder.finish_node();
      return;
    }

    if self.reportable() {
      let expected = self.expected(options);
      self.error(&expected, None, Some(site));
    }

    if !self.recovering() {
      if layout == Some(Layout::Indent) {
        self.stray_indents += 1;
      }

      self.trivia();
      self.builder.start_node(SyntaxKind::ERROR);
      self.advance(None);
      self.builder.finish_node();
    }
  }

  fn recovering(&self) -> bool {
    let index = self.significant(0);

    let first = index.map(|index| self.lexemes[index].kind);

    let immediate = index
      .filter(|index| {
        !self.language.immediates.is_empty() && self.adjacent(*index)
      })
      .and_then(|index| {
        self.language.immediates.immediate(self.lexemes[index].kind)
      });

    first.is_none()
      || self.recovery.iter().any(|follow| {
        follow.begins(first)
          || immediate.is_some_and(|kind| follow.begins(Some(kind)))
      })
  }

  fn repetition(&mut self, repetition: &'a Repetition) {
    if self.completing() {
      self.leading_bindings(&repetition.term, &mut HashSet::new());
    }

    let options = [&repetition.enter, &repetition.exit];

    match self.choose(&repetition.dispatch, &options.into_iter()) {
      Some(0) => {
        self.trace.hit(repetition.point);

        self.tasks.push(Task::Iteration {
          repetition,
          start: self.position,
        });

        self.tasks.push(Task::Term(&repetition.term));
      }
      None if self.ellipsis() => {
        self.advance(None);
        self.tasks.push(Task::Repetition(repetition));
      }
      None
        if repetition.operator != TokenKind::Question && !self.recovering() =>
      {
        self.recover(options.into_iter(), repetition.site);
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
    self.builder.start_node(SyntaxKind::ERROR);

    while let Some(lexeme) = self.lexemes.get(self.position).cloned() {
      self.token(&lexeme);
      self.position += 1;
    }

    self.builder.finish_node();
  }

  fn rule(&mut self, index: usize) {
    let production = &self.language.productions[index];

    self.recovery.push(&production.follow);

    self.tasks.push(Task::Return);

    self.production(production, 0);
  }

  pub(crate) fn run(&mut self, stop: usize) {
    while let Some(task) = self.tasks.pop() {
      if self.position > stop {
        self.tasks.push(task);
        return;
      }

      self.step(task);
    }
  }

  fn select<'b>(
    &self,
    dispatch: &Dispatch,
    options: &(impl Iterator<Item = &'b Prefixes> + Clone),
    admit: impl Fn(usize) -> bool + Copy,
  ) -> Option<usize> {
    if self.language.immediates.is_empty() {
      Self::pick(dispatch, options, admit, &self.candidates(0), || {
        self.candidates(1).chain(self.ending())
      })
    } else {
      Self::pick(dispatch, options, admit, &self.immediates(0), || {
        self.immediates(1).chain(self.ending())
      })
    }
  }

  fn significant(&self, n: usize) -> Option<usize> {
    self.lexemes[self.position..]
      .iter()
      .enumerate()
      .filter(|(_, lexeme)| !self.language.trivia(lexeme.kind))
      .nth(n)
      .map(|(index, _)| self.position + index)
  }

  pub(crate) fn site(
    language: &'a Language,
    text: &'a str,
    lexemes: Vec<Lexeme>,
    entry: Option<usize>,
    trace: T,
  ) -> Option<usize> {
    let mut interpreter =
      Self::new(language, text, lexemes, entry, Builder::silent(), trace);

    while interpreter.errors.is_empty()
      && let Some(task) = interpreter.tasks.pop()
    {
      interpreter.step(task);
    }

    interpreter.site
  }

  fn slice(&self, lexeme: &Lexeme) -> &'a str {
    self.text.get(lexeme.range.clone()).unwrap_or_default()
  }

  fn span(&self, start: usize) -> Option<Range<usize>> {
    let first = self.lexemes[start..self.position]
      .iter()
      .find(|lexeme| !self.language.trivia(lexeme.kind))?;

    Some(first.range.start..self.lexemes[self.position - 1].range.end)
  }

  fn start(&mut self, kind: SyntaxKind) -> bool {
    if !self.fits(self.builder.depth(None)) {
      return false;
    }

    self.builder.start_node(kind);

    true
  }

  fn step(&mut self, task: Task<'a>) {
    match task {
      Task::Bind { binding, start } => {
        if self.position > start {
          let offset = self.lexemes[self.position - 1].range.start;

          if self
            .bindings
            .last()
            .is_some_and(|(last, _)| *last == offset)
          {
            self.bindings.pop();
          }

          self.bindings.push((offset, binding.clone()));
        }
      }
      Task::Finish => self.builder.finish_node(),
      Task::Iteration { repetition, start } => {
        if repetition.operator != TokenKind::Question && self.position > start {
          self.tasks.push(Task::Repetition(repetition));
        }
      }
      Task::Operand { min, production } => self.production(production, min),
      Task::Operators {
        checkpoint,
        min,
        production,
      } => self.operators(production, checkpoint, min),
      Task::Repetition(repetition) => self.repetition(repetition),
      Task::Return => {
        self.recovery.pop();
      }
      Task::Term(term) => self.term(term),
      Task::Label { name, start } => {
        if let Some(range) = self.span(start) {
          self.labels.push((name.into(), range));
        }
      }
      Task::Type { start } => {
        if let Some(range) = self.span(start) {
          self.types.push(range);
        }
      }
    }
  }

  fn term(&mut self, term: &'a Term) {
    match term {
      Term::Bind { binding, term } => {
        if self.completing() {
          self.completion_bindings.push(binding.clone());
        }

        self.tasks.push(Task::Bind {
          binding,
          start: self.position,
        });

        self.tasks.push(Task::Term(term));
      }
      Term::Choice {
        branches,
        dispatch,
        site,
      } => {
        let options = branches.iter().map(|branch| &branch.prefixes);

        if let Some(index) = self.choose(dispatch, &options) {
          self.trace.hit(branches[index].point);
          self.tasks.push(Task::Term(&branches[index].term));
        } else {
          self.recover(options, *site);
        }
      }
      Term::Eof { site } => {
        if self.nth(0).is_some() {
          self.error("end of file", None, Some(*site));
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
      Term::Label { name, term } => {
        self.tasks.push(Task::Label {
          name,
          start: self.position,
        });

        self.tasks.push(Task::Term(term));
      }
      Term::Type(term) => {
        self.tasks.push(Task::Type {
          start: self.position,
        });

        self.tasks.push(Task::Term(term));
      }
      Term::Token { kind, site } => {
        self.complete([*kind]);

        let base = self.language.immediates.base(*kind);

        let (exact, spaced) = if self.language.immediates.is_empty() {
          (
            self
              .nth(0)
              .is_some_and(|first| self.language.accepts(first, *kind)),
            false,
          )
        } else {
          let candidates = self.immediates(0);

          (
            candidates.clone().any(|candidate| candidate == Some(*kind)),
            base != *kind
              && candidates.clone().any(|candidate| candidate == Some(base)),
          )
        };

        if exact {
          self.advance(Some(base));
        } else if spaced {
          self.erred = true;
          self.premature = true;

          if self.reportable() {
            self.errors.push(Diagnostic::new(
              format!(
                "expected no trivia before `{}`",
                self.language.name(base)
              ),
              self.found(),
            ));
          }

          self.advance(Some(base));
        } else if matches!(
          self.nth(0),
          Some(SyntaxKind::HOLE | SyntaxKind::ELLIPSIS)
        ) {
          self.advance(None);
        } else if self.language.layout(*kind) == Some(Layout::Dedent)
          && self.missing_indents > 0
        {
          self.missing_indents -= 1;
        } else {
          if self.language.layout(*kind) == Some(Layout::Indent) {
            self.missing_indents += 1;
          }

          self.error(
            &format!("`{}`", self.language.name(*kind)),
            Some(*kind),
            Some(*site),
          );
        }
      }
    }
  }

  fn token(&mut self, lexeme: &Lexeme) {
    self.builder.token(lexeme.kind, self.slice(lexeme));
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
