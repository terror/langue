use super::*;

#[derive(Clone)]
pub(crate) struct Cursor {
  accept: Option<(SyntaxKind, usize)>,
  indenter: Option<Rc<Indenter>>,
  modes: Rc<Vec<usize>>,
  pub(crate) position: usize,
  pub(crate) start: usize,
  pub(crate) state: StateID,
}

impl Cursor {
  pub(crate) fn advance(
    &self,
    state: StateID,
    length: usize,
    accept: Option<(SyntaxKind, usize)>,
  ) -> Self {
    Self {
      accept: accept
        .map(|(kind, offset)| (kind, self.position + offset))
        .or(self.accept),
      indenter: self.indenter.clone(),
      modes: self.modes.clone(),
      position: self.position + length,
      start: self.start,
      state,
    }
  }

  pub(crate) fn close(
    &mut self,
    language: &Language,
    dfas: &[&ModeDfa],
    stream: &[u8],
    emit: &mut impl FnMut(Lexeme),
  ) -> Result<(), Stop> {
    while self.start < stream.len() {
      let dfa = dfas[self.mode()];

      let kind = dfa
        .kind(dfa.eoi(self.state))
        .filter(|_| self.position > self.start);

      if let Some(kind) = kind {
        self.emit(language, dfas, kind, self.position, stream, emit);
        continue;
      }

      let Some((kind, end)) = self.accept.take() else {
        return Err(Stop::Dead);
      };

      self.emit(language, dfas, kind, end, stream, emit);

      self.feed(language, dfas, stream, emit)?;
    }

    Ok(())
  }

  fn emit(
    &mut self,
    language: &Language,
    dfas: &[&ModeDfa],
    kind: SyntaxKind,
    end: usize,
    stream: &[u8],
    emit: &mut impl FnMut(Lexeme),
  ) {
    let lexeme = Lexeme {
      kind,
      range: self.start..end,
    };

    match &mut self.indenter {
      Some(indenter) => {
        Rc::make_mut(indenter).push(language, stream, lexeme, emit);
      }
      None => emit(lexeme),
    }

    language.transition(Rc::make_mut(&mut self.modes), kind);

    self.accept = None;
    self.position = end;
    self.start = end;
    self.state = dfas[self.mode()].initial();
  }

  pub(crate) fn feed(
    &mut self,
    language: &Language,
    dfas: &[&ModeDfa],
    stream: &[u8],
    emit: &mut impl FnMut(Lexeme),
  ) -> Result<(), Stop> {
    while self.position < stream.len() {
      let dfa = dfas[self.mode()];

      let next = dfa.next(self.state, stream[self.position]);

      if dfa.quit(next) {
        return Err(Stop::Quit);
      }

      if self.position > self.start
        && let Some(kind) = dfa.accepting(next)
      {
        self.accept = Some((kind, self.position));
      }

      if !dfa.dead(next) && !dfa.live(next).is_empty() {
        self.state = next;
        self.position += 1;
        continue;
      }

      let Some((kind, end)) = self.accept.take() else {
        return Err(Stop::Dead);
      };

      self.emit(language, dfas, kind, end, stream, emit);
    }

    Ok(())
  }

  pub(crate) fn finish(
    &mut self,
    language: &Language,
    stream: &[u8],
    emit: &mut impl FnMut(Lexeme),
  ) {
    if let Some(indenter) = &mut self.indenter {
      Rc::make_mut(indenter).finish(language, stream.len(), emit);
    }
  }

  pub(crate) fn layout(
    &self,
    language: &Language,
    stream: &[u8],
    kind: SyntaxKind,
  ) -> Vec<SyntaxKind> {
    let lexeme = Lexeme {
      kind,
      range: self.start..self.start,
    };

    let mut kinds = Vec::new();

    let mut collect = |lexeme: Lexeme| {
      if !language.trivia(lexeme.kind) {
        kinds.push(lexeme.kind);
      }
    };

    match &self.indenter {
      Some(indenter) => {
        Indenter::clone(indenter).push(language, stream, lexeme, &mut collect);
      }
      None => collect(lexeme),
    }

    kinds
  }

  pub(crate) fn mode(&self) -> usize {
    self.modes.last().copied().unwrap_or_default()
  }

  pub(crate) fn new(language: &Language, dfas: &[&ModeDfa]) -> Self {
    Self {
      accept: None,
      indenter: (!language.layouts.is_empty())
        .then(|| Rc::new(Indenter::new())),
      modes: Rc::new(vec![0]),
      position: 0,
      start: 0,
      state: dfas[0].initial(),
    }
  }

  pub(crate) fn open(&self) -> bool {
    self.position > self.start
  }

  pub(crate) fn split(
    &self,
    language: &Language,
    dfas: &[&ModeDfa],
    stream: &[u8],
    emit: &mut impl FnMut(Lexeme),
  ) -> Option<Result<Self, Stop>> {
    let (kind, end) = self.accept?;

    let dfa = dfas[self.mode()];

    if dfa.kind(dfa.eoi(self.state)).is_some() {
      return None;
    }

    let mut cursor = self.clone();

    cursor.emit(language, dfas, kind, end, stream, emit);

    Some(
      cursor
        .feed(language, dfas, &stream[..self.position], emit)
        .map(|()| cursor),
    )
  }
}
