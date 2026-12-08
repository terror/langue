use super::*;

#[derive(Debug)]
pub(crate) struct ModeDfa {
  dfa: dense::DFA<Vec<u32>>,
  kinds: Vec<SyntaxKind>,
  start: StateID,
}

impl ModeDfa {
  const SIZE_LIMIT: usize = 1 << 22;

  fn longest(
    &self,
    state: StateID,
    length: usize,
  ) -> Option<(SyntaxKind, usize)> {
    if length == 0 || !self.dfa.is_match_state(state) {
      return None;
    }

    let pattern = (0..self.dfa.match_len(state))
      .map(|index| self.dfa.match_pattern(state, index))
      .min()?;

    Some((self.kinds[pattern.as_usize()], length))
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
  ) -> Result<Option<(SyntaxKind, usize)>, MatchError> {
    let mut state = self.start;

    let mut longest = None;

    for (offset, &byte) in text.as_bytes().iter().enumerate() {
      state = self.dfa.next_state(state, byte);

      if self.dfa.is_quit_state(state) {
        return Err(MatchError::quit(byte, offset));
      }

      if self.dfa.is_dead_state(state) {
        return Ok(longest);
      }

      longest = self.longest(state, offset).or(longest);
    }

    state = self.dfa.next_eoi_state(state);

    Ok(self.longest(state, text.len()).or(longest))
  }
}
