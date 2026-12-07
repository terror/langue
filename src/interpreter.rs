use super::*;

pub(crate) struct Interpreter<'a> {
  builder: GreenNodeBuilder<'static>,
  errors: Vec<Diagnostic>,
  language: &'a Language,
  lexemes: Vec<Lexeme>,
  position: usize,
  recovery: Vec<&'a Prefixes>,
  text: &'a str,
}

impl<'a> Interpreter<'a> {
  fn advance(&mut self) {
    self.trivia();

    if let Some(lexeme) = self.lexemes.get(self.position).cloned() {
      self.token(&lexeme);
      self.position += 1;
    }
  }

  fn alternative(&mut self, production: &'a Production) {
    let branch = match production.branches.as_slice() {
      [branch] => Some(branch),
      branches => self
        .choose(
          &branches
            .iter()
            .map(|(_, branch)| &branch.prefixes)
            .collect::<Vec<&Prefixes>>(),
        )
        .map(|index| &branches[index]),
    };

    self.trivia();

    if let Some((kind, branch)) = branch {
      self.builder.start_node((*kind).into());
      self.expression(&branch.expression);
    } else {
      self.builder.start_node(production.kind.into());

      let expected = self.expected(
        production
          .branches
          .iter()
          .map(|(_, branch)| &branch.prefixes),
      );

      self.recover(&expected);
    }

    self.builder.finish_node();
  }

  fn choose(&self, options: &[&Prefixes]) -> Option<usize> {
    let first = self.nth(0);

    let candidates = options
      .iter()
      .enumerate()
      .filter(|(_, prefixes)| prefixes.begins(first))
      .map(|(index, _)| index)
      .collect::<Vec<usize>>();

    match candidates.as_slice() {
      [] => None,
      [index] => Some(*index),
      candidates => {
        let second = self.nth(1);

        candidates
          .iter()
          .copied()
          .find(|index| options[*index].matches(first, second))
          .or(candidates.first().copied())
      }
    }
  }

  fn error(&mut self, expected: &str) {
    let (found, range) = match self.peek() {
      Some(lexeme) => (
        format!("`{}`", &self.text[lexeme.range.clone()]),
        lexeme.range.clone(),
      ),
      None => ("end of file".into(), self.text.len()..self.text.len()),
    };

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

  fn expression(&mut self, expression: &'a Expr) {
    match expression {
      Expr::Choice(branches) => {
        let options = branches
          .iter()
          .map(|branch| &branch.prefixes)
          .collect::<Vec<&Prefixes>>();

        if let Some(index) = self.choose(&options) {
          self.expression(&branches[index].expression);
        } else {
          let expected = self.expected(options.into_iter());
          self.recover(&expected);
        }
      }
      Expr::Repetition {
        enter,
        exit,
        expression,
        operator,
      } => {
        if *operator == TokenKind::Plus {
          self.expression(expression);
        }

        loop {
          match self.choose(&[enter, exit]) {
            Some(0) => {
              let start = self.position;

              self.expression(expression);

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
      Expr::Rule(index) => self.rule(*index),
      Expr::Sequence(expressions) => {
        for expression in expressions {
          self.expression(expression);
        }
      }
      Expr::Token(kind) => {
        if self.nth(0) == Some(*kind) {
          self.advance();
        } else {
          self.error(&format!("`{}`", self.language.name(*kind)));
        }
      }
    }
  }

  fn nth(&self, n: usize) -> Option<SyntaxKind> {
    self.lexemes[self.position..]
      .iter()
      .filter(|lexeme| !self.language.trivia(lexeme.kind))
      .nth(n)
      .map(|lexeme| lexeme.kind)
  }

  pub(crate) fn parse(language: &'a Language, text: &'a str) -> Parse {
    let mut interpreter = Self {
      builder: GreenNodeBuilder::new(),
      errors: Vec::new(),
      language,
      lexemes: language.lex(text),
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

      interpreter.builder.start_node(SyntaxKind::ERROR.into());

      while let Some(lexeme) =
        interpreter.lexemes.get(interpreter.position).cloned()
      {
        interpreter.token(&lexeme);
        interpreter.position += 1;
      }

      interpreter.builder.finish_node();
    }

    interpreter.builder.finish_node();

    Parse {
      errors: interpreter.errors,
      green: interpreter.builder.finish(),
    }
  }

  fn peek(&self) -> Option<&Lexeme> {
    self.lexemes[self.position..]
      .iter()
      .find(|lexeme| !self.language.trivia(lexeme.kind))
  }

  fn pratt(&mut self, production: &'a Production, min: u64) {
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

    match self.choose(&options) {
      Some(index) if index < production.branches.len() => {
        let (kind, branch) = &production.branches[index];
        self.builder.start_node((*kind).into());
        self.expression(&branch.expression);
        self.builder.finish_node();
      }
      Some(index) => {
        let operator = prefix[index - production.branches.len()];
        self.builder.start_node(operator.kind.into());
        self.expression(&operator.branch.expression);
        self.pratt(production, u64::from(operator.precedence));
        self.builder.finish_node();
      }
      None => {
        self.builder.start_node(production.kind.into());
        let expected = self.expected(options.into_iter());
        self.recover(&expected);
        self.builder.finish_node();
      }
    }

    while let Some(operator) = production.operators.iter().find(|operator| {
      operator.fixity != Fixity::Prefix
        && u64::from(operator.precedence) >= min
        && operator.branch.prefixes.begins(self.nth(0))
    }) {
      self.builder.start_node_at(checkpoint, operator.kind.into());
      self.expression(&operator.branch.expression);

      match operator.fixity {
        Fixity::Left => {
          self.pratt(production, u64::from(operator.precedence) + 1);
        }
        Fixity::Right => self.pratt(production, u64::from(operator.precedence)),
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
      self.advance();
      self.builder.finish_node();
    }
  }

  fn recovering(&self) -> bool {
    let first = self.nth(0);

    first.is_none() || self.recovery.iter().any(|follow| follow.begins(first))
  }

  fn rule(&mut self, index: usize) {
    let production = &self.language.productions[index];

    self.recovery.push(&production.follow);

    if production.operators.is_empty() {
      self.alternative(production);
    } else {
      self.pratt(production, 0);
    }

    self.recovery.pop();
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
