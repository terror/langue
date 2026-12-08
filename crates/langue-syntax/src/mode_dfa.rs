use super::*;

#[derive(Debug)]
pub(crate) struct ModeDfa {
  dfa: dense::DFA<Vec<u32>>,
  kinds: Vec<SyntaxKind>,
  reach: OnceLock<ModeTable>,
  start: StateID,
}

impl ModeDfa {
  const SIZE_LIMIT: usize = 1 << 22;

  fn accept(&self, state: StateID, length: usize) -> Option<(StateID, usize)> {
    (length > 0 && self.dfa.is_match_state(state)).then_some((state, length))
  }

  pub(crate) fn accepting(&self, state: StateID) -> Option<SyntaxKind> {
    self
      .reach()
      .matched
      .get(self.index(state))
      .copied()
      .flatten()
  }

  pub(crate) fn dead(&self, state: StateID) -> bool {
    self.dfa.is_dead_state(state)
  }

  pub(crate) fn eoi(&self, state: StateID) -> StateID {
    self.dfa.next_eoi_state(state)
  }

  fn index(&self, state: StateID) -> usize {
    state.as_usize() >> self.dfa.stride2()
  }

  pub(crate) fn initial(&self) -> StateID {
    self.start
  }

  pub(crate) fn kind(&self, state: StateID) -> Option<SyntaxKind> {
    if !self.dfa.is_match_state(state) {
      return None;
    }

    let pattern = (0..self.dfa.match_len(state))
      .map(|index| self.dfa.match_pattern(state, index))
      .min()?;

    Some(self.kinds[pattern.as_usize()])
  }

  fn kinds(&self, state: StateID) -> Vec<SyntaxKind> {
    if !self.dfa.is_match_state(state) {
      return Vec::new();
    }

    (0..self.dfa.match_len(state))
      .map(|index| self.kinds[self.dfa.match_pattern(state, index).as_usize()])
      .collect()
  }

  pub(crate) fn live(&self, state: StateID) -> &[SyntaxKind] {
    self
      .reach()
      .live
      .get(self.index(state))
      .map_or(&[], Vec::as_slice)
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
      reach: OnceLock::new(),
      start,
    })
  }

  pub(crate) fn next(&self, state: StateID, byte: u8) -> StateID {
    self.dfa.next_state(state, byte)
  }

  pub(crate) fn quit(&self, state: StateID) -> bool {
    self.dfa.is_quit_state(state)
  }

  fn reach(&self) -> &ModeTable {
    self.reach.get_or_init(|| self.reachable())
  }

  fn reachable(&self) -> ModeTable {
    let bytes = self
      .dfa
      .byte_classes()
      .representatives(..)
      .filter_map(Unit::as_u8)
      .collect::<Vec<u8>>();

    let mut successors = HashMap::<StateID, Vec<StateID>>::new();

    let mut queue = vec![self.start];

    while let Some(state) = queue.pop() {
      if successors.contains_key(&state) {
        continue;
      }

      let next = bytes
        .iter()
        .map(|byte| self.dfa.next_state(state, *byte))
        .chain([self.dfa.next_eoi_state(state)])
        .filter(|next| !self.dead(*next) && !self.quit(*next))
        .collect::<Vec<StateID>>();

      queue.extend(next.iter().copied());

      successors.insert(state, next);
    }

    let mut reach = successors
      .keys()
      .map(|state| (*state, self.kind(*state).into_iter().collect()))
      .collect::<HashMap<StateID, BTreeSet<SyntaxKind>>>();

    loop {
      let mut changed = false;

      for (state, next) in &successors {
        let kinds = next
          .iter()
          .flat_map(|next| reach[next].iter().copied())
          .collect::<Vec<SyntaxKind>>();

        let entry = reach.get_mut(state).unwrap();

        for kind in kinds {
          changed |= entry.insert(kind);
        }
      }

      if !changed {
        break;
      }
    }

    let len = successors
      .keys()
      .map(|state| self.index(*state) + 1)
      .max()
      .unwrap_or(0);

    let mut live = vec![Vec::new(); len];

    let mut matched = vec![None; len];

    for (state, next) in &successors {
      matched[self.index(*state)] = self.kind(*state);

      live[self.index(*state)] = next
        .iter()
        .flat_map(|next| reach[next].iter().copied())
        .collect::<BTreeSet<SyntaxKind>>()
        .into_iter()
        .collect();
    }

    ModeTable { live, matched }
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
      matches: vec![Vec::new()],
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
      table.matches.push(self.kinds(end));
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
