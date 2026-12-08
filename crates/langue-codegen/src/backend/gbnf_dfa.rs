use super::*;

pub(crate) struct GbnfDfa {
  pub(crate) complete: Vec<bool>,
  pub(crate) edges: Vec<Vec<Option<usize>>>,
  pub(crate) matches: Vec<Vec<usize>>,
}

impl GbnfDfa {
  const SIZE_LIMIT: usize = 1 << 22;

  pub(crate) fn live(&self, accepting: &[usize]) -> Vec<bool> {
    let mut live = vec![false; self.edges.len()];

    for &state in accepting {
      live[state] = true;
    }

    loop {
      let mut changed = false;

      for (state, row) in self.edges.iter().enumerate() {
        if !live[state] && row.iter().flatten().any(|&next| live[next]) {
          live[state] = true;
          changed = true;
        }
      }

      if !changed {
        break;
      }
    }

    live
  }

  pub(crate) fn matches(&self, text: &str) -> bool {
    let mut state = 0;

    for &byte in text.as_bytes() {
      let Some(next) = self.edges[state][usize::from(byte)] else {
        return false;
      };

      state = next;
    }

    self.complete[state]
  }

  pub(crate) fn new(patterns: &[String]) -> Option<Self> {
    let dfa = dense::Builder::new()
      .configure(
        dense::Config::new()
          .determinize_size_limit(Some(Self::SIZE_LIMIT))
          .dfa_size_limit(Some(Self::SIZE_LIMIT))
          .match_kind(MatchKind::All)
          .start_kind(StartKind::Anchored),
      )
      .build_many(patterns)
      .ok()?;

    let start = dfa
      .start_state(&start::Config::new().anchored(Anchored::Yes))
      .ok()?;

    let mut ids = HashMap::from([(start, 0)]);

    let mut states = vec![start];

    let mut edges = Vec::<Vec<Option<usize>>>::new();

    while let Some(&state) = states.get(edges.len()) {
      let row = (0..=u8::MAX)
        .map(|byte| {
          let next = dfa.next_state(state, byte);

          if dfa.is_dead_state(next) || dfa.is_quit_state(next) {
            return None;
          }

          Some(*ids.entry(next).or_insert_with(|| {
            states.push(next);
            states.len() - 1
          }))
        })
        .collect();

      edges.push(row);
    }

    let matches = states
      .iter()
      .map(|&state| {
        let end = dfa.next_eoi_state(state);

        if !dfa.is_match_state(end) {
          return Vec::new();
        }

        (0..dfa.match_len(end))
          .map(|index| dfa.match_pattern(end, index).as_usize())
          .collect()
      })
      .collect::<Vec<Vec<usize>>>();

    let complete = matches
      .iter()
      .map(|matches| !matches.is_empty())
      .collect::<Vec<bool>>();

    let mut dfa = Self {
      complete,
      edges,
      matches,
    };

    let accepting = (0..dfa.complete.len())
      .filter(|&state| dfa.complete[state])
      .collect::<Vec<usize>>();

    let viable = dfa.live(&accepting);

    for row in &mut dfa.edges {
      for edge in row {
        *edge = edge.filter(|&next| viable[next]);
      }
    }

    Some(dfa)
  }
}
