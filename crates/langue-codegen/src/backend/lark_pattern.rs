use super::*;

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum LarkPattern {
  Alternation(Vec<Self>),
  Class(BTreeSet<u8>),
  Concatenation(Vec<Self>),
  Empty,
  Plus(Box<Self>),
  Repetition(Box<Self>),
}

impl LarkPattern {
  pub(crate) const NEVER: Self = Self::Alternation(Vec::new());

  fn alternation(a: Option<Self>, b: Self) -> Self {
    let Some(a) = a else {
      return b;
    };

    let mut classes = BTreeSet::new();

    let mut alternatives = BTreeSet::new();

    for alternative in [a, b] {
      let flattened = match alternative {
        Self::Alternation(alternatives) => alternatives,
        alternative => vec![alternative],
      };

      for alternative in flattened {
        match alternative {
          Self::Class(bytes) => classes.extend(bytes),
          alternative => {
            alternatives.insert(alternative);
          }
        }
      }
    }

    if !classes.is_empty() {
      alternatives.insert(Self::Class(classes));
    }

    let mut alternatives = alternatives.into_iter().collect::<Vec<Self>>();

    if alternatives.len() == 1 {
      return alternatives.remove(0);
    }

    Self::Alternation(alternatives)
  }

  fn byte(byte: u8) -> String {
    if byte.is_ascii_alphanumeric() {
      return char::from(byte).into();
    }

    if byte.is_ascii_punctuation() {
      return format!("\\{}", char::from(byte));
    }

    format!("\\x{byte:02x}")
  }

  fn concatenation(elements: Vec<Self>) -> Self {
    let mut flattened = Vec::new();

    for element in elements {
      match element {
        Self::Concatenation(elements) => flattened.extend(elements),
        Self::Empty => {}
        Self::Repetition(pattern) if flattened.last() == Some(&*pattern) => {
          flattened.pop();
          flattened.push(Self::Plus(pattern));
        }
        element => flattened.push(element),
      }
    }

    match flattened.len() {
      0 => Self::Empty,
      1 => flattened.remove(0),
      _ => Self::Concatenation(flattened),
    }
  }

  pub(crate) fn paths(
    table: &DfaTable,
    starts: &[(usize, Self)],
    accept: impl Fn(usize) -> bool,
    stop: impl Fn(usize) -> bool,
  ) -> Option<Self> {
    let states = table.transitions.len();

    let mut forward = vec![false; states];

    let mut pending = starts
      .iter()
      .map(|(state, _)| *state)
      .collect::<Vec<usize>>();

    while let Some(state) = pending.pop() {
      if state == 0 || forward[state] {
        continue;
      }

      forward[state] = true;

      if !stop(state) {
        pending.extend(&table.transitions[state]);
      }
    }

    let mut backward = (0..states)
      .map(|state| forward[state] && accept(state))
      .collect::<Vec<bool>>();

    let mut changed = true;

    while changed {
      changed = false;

      for state in 1..states {
        if !forward[state] || backward[state] || stop(state) {
          continue;
        }

        if table.transitions[state].iter().any(|next| backward[*next]) {
          backward[state] = true;
          changed = true;
        }
      }
    }

    let relevant = (0..states)
      .filter(|state| *state != 0 && backward[*state])
      .collect::<Vec<usize>>();

    let next = |state: usize, byte: u8| {
      table.transitions[state][usize::from(table.classes[usize::from(byte)])]
    };

    let mut blocks = relevant
      .iter()
      .map(|state| (*state, usize::from(accept(*state))))
      .collect::<BTreeMap<usize, usize>>();

    let mut count = blocks.values().collect::<BTreeSet<&usize>>().len();

    loop {
      let mut signatures =
        BTreeMap::<(usize, Vec<Option<usize>>), usize>::new();

      let mut refined = BTreeMap::new();

      for &state in &relevant {
        let outgoing = if stop(state) {
          Vec::new()
        } else {
          (0..=u8::MAX)
            .map(|byte| blocks.get(&next(state, byte)).copied())
            .collect()
        };

        let id = signatures.len();

        let id = *signatures.entry((blocks[&state], outgoing)).or_insert(id);

        refined.insert(state, id);
      }

      blocks = refined;

      if signatures.len() == count {
        break;
      }

      count = signatures.len();
    }

    let start = count;

    let end = count + 1;

    let mut edges = BTreeMap::<(usize, usize), Self>::new();

    let add = |edges: &mut BTreeMap<(usize, usize), Self>,
               from: usize,
               to: usize,
               pattern: Self| {
      let existing = edges.remove(&(from, to));
      edges.insert((from, to), Self::alternation(existing, pattern));
    };

    for (state, pattern) in starts {
      let Some(&block) = blocks.get(state) else {
        continue;
      };

      if let Self::Class(bytes) = pattern
        && !bytes.iter().all(u8::is_ascii)
      {
        return None;
      }

      add(&mut edges, start, block, pattern.clone());
    }

    let mut visited = BTreeSet::new();

    for &state in &relevant {
      let block = blocks[&state];

      if !visited.insert(block) {
        continue;
      }

      if accept(state) {
        add(&mut edges, block, end, Self::Empty);
      }

      if stop(state) {
        continue;
      }

      for byte in 0..=u8::MAX {
        let Some(&target) = blocks.get(&next(state, byte)) else {
          continue;
        };

        if !byte.is_ascii() {
          return None;
        }

        add(
          &mut edges,
          block,
          target,
          Self::Class(BTreeSet::from([byte])),
        );
      }
    }

    let mut remaining = (0..count).collect::<Vec<usize>>();

    while !remaining.is_empty() {
      let cost = |state: usize| {
        let incoming = edges.keys().filter(|(_, to)| *to == state).count();
        let outgoing = edges.keys().filter(|(from, _)| *from == state).count();
        incoming * outgoing
      };

      let index =
        (0..remaining.len()).min_by_key(|index| cost(remaining[*index]))?;

      let state = remaining.swap_remove(index);

      let repetition = edges
        .remove(&(state, state))
        .map(|pattern| Self::Repetition(Box::new(pattern)));

      let incoming = edges
        .iter()
        .filter(|((_, to), _)| *to == state)
        .map(|((from, _), pattern)| (*from, pattern.clone()))
        .collect::<Vec<(usize, Self)>>();

      let outgoing = edges
        .iter()
        .filter(|((from, _), _)| *from == state)
        .map(|((_, to), pattern)| (*to, pattern.clone()))
        .collect::<Vec<(usize, Self)>>();

      edges.retain(|(from, to), _| *from != state && *to != state);

      for (from, before) in &incoming {
        for (to, after) in &outgoing {
          let pattern = Self::concatenation(vec![
            before.clone(),
            repetition.clone().unwrap_or(Self::Empty),
            after.clone(),
          ]);

          add(&mut edges, *from, *to, pattern);
        }
      }
    }

    Some(edges.remove(&(start, end)).unwrap_or(Self::NEVER))
  }
}

impl Display for LarkPattern {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    match self {
      Self::Alternation(alternatives) => {
        write!(f, "(?:")?;

        for (index, alternative) in alternatives.iter().enumerate() {
          if index > 0 {
            write!(f, "|")?;
          }

          write!(f, "{alternative}")?;
        }

        write!(f, ")")
      }
      Self::Class(bytes) if bytes.len() == 1 => {
        let byte = bytes.first().copied().unwrap_or_default();
        write!(f, "{}", Self::byte(byte))
      }
      Self::Class(bytes) => {
        write!(f, "[")?;

        let bytes = bytes.iter().copied().collect::<Vec<u8>>();

        let mut index = 0;

        while index < bytes.len() {
          let start = bytes[index];

          let mut end = start;

          while index + 1 < bytes.len() && bytes[index + 1] == end + 1 {
            index += 1;
            end = bytes[index];
          }

          if start == end {
            write!(f, "{}", Self::byte(start))?;
          } else {
            write!(f, "{}-{}", Self::byte(start), Self::byte(end))?;
          }

          index += 1;
        }

        write!(f, "]")
      }
      Self::Concatenation(elements) => {
        for element in elements {
          write!(f, "{element}")?;
        }

        Ok(())
      }
      Self::Empty => Ok(()),
      Self::Plus(pattern) => match **pattern {
        Self::Alternation(_) | Self::Class(_) => write!(f, "{pattern}+"),
        _ => write!(f, "(?:{pattern})+"),
      },
      Self::Repetition(pattern) => match **pattern {
        Self::Alternation(_) | Self::Class(_) => write!(f, "{pattern}*"),
        _ => write!(f, "(?:{pattern})*"),
      },
    }
  }
}
