use super::*;

#[derive(Debug)]
pub(crate) struct ModeDfa {
  dfa: dense::DFA<Vec<u32>>,
  kinds: Vec<SyntaxKind>,
  start: StateID,
}

impl ModeDfa {
  const SIZE_LIMIT: usize = 1 << 22;

  fn accept(&self, state: StateID, length: usize) -> Option<(StateID, usize)> {
    (length > 0 && self.dfa.is_match_state(state)).then_some((state, length))
  }

  fn kind(&self, state: StateID) -> Option<SyntaxKind> {
    if !self.dfa.is_match_state(state) {
      return None;
    }

    let pattern = (0..self.dfa.match_len(state))
      .map(|index| self.dfa.match_pattern(state, index))
      .min()?;

    Some(self.kinds[pattern.as_usize()])
  }

  pub(crate) fn new(patterns: &[(SyntaxKind, String)]) -> Option<Self> {
    let regexes = patterns
      .iter()
      .map(|(_, pattern)| pattern.as_str())
      .collect::<Vec<&str>>();

    let dfa = dense::Builder::new()
      .configure(
        dense::Config::new()
          .determinize_size_limit(Some(Self::SIZE_LIMIT))
          .dfa_size_limit(Some(Self::SIZE_LIMIT))
          .match_kind(MatchKind::All)
          .start_kind(StartKind::Anchored)
          .unicode_word_boundary(true),
      )
      .build_many(&regexes)
      .ok()?;

    let start = dfa
      .start_state(&start::Config::new().anchored(Anchored::Yes))
      .ok()?;

    Some(Self {
      dfa,
      kinds: patterns.iter().map(|(kind, _)| *kind).collect(),
      start,
    })
  }

  pub(crate) fn scan(
    &self,
    text: &str,
  ) -> Result<(Option<(SyntaxKind, usize)>, usize), MatchError> {
    let mut state = self.start;

    let mut longest = None;

    for (offset, &byte) in text.as_bytes().iter().enumerate() {
      state = self.dfa.next_state(state, byte);

      if self.dfa.is_quit_state(state) {
        return Err(MatchError::quit(byte, offset));
      }

      if self.dfa.is_dead_state(state) {
        return Ok((self.token(longest), offset + 1));
      }

      longest = self.accept(state, offset).or(longest);
    }

    state = self.dfa.next_eoi_state(state);

    Ok((
      self.token(self.accept(state, text.len()).or(longest)),
      text.len() + 1,
    ))
  }

  pub(crate) fn table(&self) -> Option<DfaTable> {
    let classes = self.dfa.byte_classes();

    let width = classes.alphabet_len() - 1;

    let mut table = DfaTable {
      accepts: vec![None],
      classes: (0..=u8::MAX).map(|byte| classes.get(byte)).collect(),
      ends: vec![None],
      transitions: vec![vec![0; width]],
    };

    let mut ids = HashMap::from([(self.start, 1)]);

    let mut states = vec![self.start];

    let mut index = 0;

    while let Some(&state) = states.get(index) {
      index += 1;

      let mut row = vec![0; width];

      for byte in 0..=u8::MAX {
        let next = self.dfa.next_state(state, byte);

        if self.dfa.is_quit_state(next) {
          return None;
        }

        if self.dfa.is_dead_state(next) {
          continue;
        }

        row[usize::from(classes.get(byte))] =
          *ids.entry(next).or_insert_with(|| {
            states.push(next);
            states.len()
          });
      }

      let end = self.dfa.next_eoi_state(state);

      if self.dfa.is_quit_state(end) {
        return None;
      }

      table.accepts.push(self.kind(state));
      table.ends.push(self.kind(end));
      table.transitions.push(row);
    }

    Some(table)
  }

  fn token(
    &self,
    longest: Option<(StateID, usize)>,
  ) -> Option<(SyntaxKind, usize)> {
    let (state, length) = longest?;

    Some((self.kind(state)?, length))
  }
}
