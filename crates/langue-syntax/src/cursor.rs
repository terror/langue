use super::*;

#[derive(Clone)]
pub(crate) struct Cursor {
  accept: Option<(SyntaxKind, usize)>,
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
        self.emit(language, dfas, kind, self.position, emit);
        continue;
      }

      let Some((kind, end)) = self.accept.take() else {
        return Err(Stop::Dead);
      };

      self.emit(language, dfas, kind, end, emit);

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
    emit: &mut impl FnMut(Lexeme),
  ) {
    emit(Lexeme {
      kind,
      range: self.start..end,
    });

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

      self.emit(language, dfas, kind, end, emit);
    }

    Ok(())
  }

  pub(crate) fn mode(&self) -> usize {
    self.modes.last().copied().unwrap_or_default()
  }

  pub(crate) fn new(dfas: &[&ModeDfa]) -> Self {
    Self {
      accept: None,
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

    cursor.emit(language, dfas, kind, end, emit);

    Some(
      cursor
        .feed(language, dfas, &stream[..self.position], emit)
        .map(|()| cursor),
    )
  }
}
