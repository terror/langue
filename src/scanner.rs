use super::*;

#[derive(Debug)]
pub(crate) struct Scanner {
  kinds: Vec<SyntaxKind>,
  literals: AhoCorasick,
  regexes: Vec<(SyntaxKind, Regex)>,
}

impl Scanner {
  pub(crate) fn new(
    patterns: &[(SyntaxKind, Pattern)],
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

    Ok(Self {
      kinds,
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
    modes: &Modes,
    mode: usize,
  ) -> Option<(SyntaxKind, usize)> {
    let literal = self
      .literals
      .find(
        aho_corasick::Input::new(text).anchored(aho_corasick::Anchored::Yes),
      )
      .map(|found| (self.kinds[found.pattern()], found.len()))
      .filter(|(kind, length)| *length > 0 && modes.active(*kind, mode));

    let regex = self
      .regexes
      .iter()
      .enumerate()
      .filter(|(_, (kind, _))| modes.active(*kind, mode))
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
