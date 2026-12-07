use super::*;

#[derive(Debug)]
pub(crate) struct Scanner {
  active: Vec<Vec<usize>>,
  kinds: Vec<SyntaxKind>,
  literal_modes: Vec<bool>,
  literals: AhoCorasick,
  regexes: Vec<(SyntaxKind, Regex)>,
}

impl Scanner {
  pub(crate) fn new(
    patterns: &[(SyntaxKind, Pattern)],
    modes: &Modes,
    count: usize,
  ) -> Result<Self, aho_corasick::BuildError> {
    let mut kinds = Vec::new();
    let mut literals = Vec::new();
    let mut regexes = Vec::new();

    for (kind, pattern) in patterns {
      match pattern {
        Pattern::Literal(literal) => {
          kinds.push(*kind);
          literals.push(literal.as_str());
        }
        Pattern::Regex(regex) => regexes.push((*kind, regex.clone())),
      }
    }

    let literal_modes = (0..count)
      .map(|mode| kinds.iter().all(|kind| modes.active(*kind, mode)))
      .collect();

    Ok(Self {
      active: (0..count)
        .map(|mode| {
          regexes
            .iter()
            .enumerate()
            .filter(|(_, (kind, _))| modes.active(*kind, mode))
            .map(|(index, _)| index)
            .collect()
        })
        .collect(),
      kinds,
      literal_modes,
      literals: AhoCorasick::builder()
        .match_kind(aho_corasick::MatchKind::LeftmostLongest)
        .start_kind(aho_corasick::StartKind::Anchored)
        .build(literals)?,
      regexes,
    })
  }

  pub(crate) fn scan(
    &self,
    text: &str,
    mode: usize,
  ) -> Option<(SyntaxKind, usize)> {
    let literal = if self.literal_modes[mode] {
      self
        .literals
        .find(
          aho_corasick::Input::new(text).anchored(aho_corasick::Anchored::Yes),
        )
        .filter(|found| !found.is_empty())
        .map(|found| (self.kinds[found.pattern()], found.len()))
    } else {
      None
    };

    let regex = self.active[mode]
      .iter()
      .map(|i| (*i, &self.regexes[*i]))
      .filter_map(|(i, (kind, regex))| {
        let length = regex.find(text)?.end();
        (length > 0).then_some((length, Reverse(i), *kind))
      })
      .max()
      .map(|(length, _, kind)| (kind, length));

    match (literal, regex) {
      (Some(literal), Some(regex)) if regex.1 > literal.1 => Some(regex),
      (Some(literal), _) => Some(literal),
      (None, regex) => regex,
    }
  }
}
