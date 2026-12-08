use super::*;

#[derive(Debug)]
pub(crate) struct Scanner {
  active: Vec<Vec<Vec<usize>>>,
  pub(crate) dfas: Vec<Option<ModeDfa>>,
  kinds: Vec<SyntaxKind>,
  literal_bytes: [bool; 256],
  literal_modes: Vec<bool>,
  literals: AhoCorasick,
  regexes: Vec<(SyntaxKind, TokenRegex)>,
}

impl Scanner {
  fn first_bytes(hir: &hir::Hir, bytes: &mut [bool; 256]) -> bool {
    match hir.kind() {
      hir::HirKind::Alternation(alternatives) => {
        let nullable = alternatives
          .iter()
          .map(|alternative| Self::first_bytes(alternative, bytes))
          .collect::<Vec<bool>>();

        nullable.contains(&true)
      }
      hir::HirKind::Capture(capture) => Self::first_bytes(&capture.sub, bytes),
      hir::HirKind::Class(hir::Class::Bytes(class)) => {
        for range in class.ranges() {
          bytes[usize::from(range.start())..=usize::from(range.end())]
            .fill(true);
        }

        false
      }
      hir::HirKind::Class(hir::Class::Unicode(class)) => {
        for range in class.ranges() {
          let start = Self::lead(range.start());
          let end = Self::lead(range.end());
          bytes[usize::from(start)..=usize::from(end)].fill(true);
        }

        false
      }
      hir::HirKind::Concat(concatenation) => concatenation
        .iter()
        .all(|element| Self::first_bytes(element, bytes)),
      hir::HirKind::Empty | hir::HirKind::Look(_) => true,
      hir::HirKind::Literal(hir::Literal(literal)) => match literal.first() {
        Some(&byte) => {
          bytes[usize::from(byte)] = true;
          false
        }
        None => true,
      },
      hir::HirKind::Repetition(repetition) => {
        let nullable = Self::first_bytes(&repetition.sub, bytes);
        repetition.min == 0 || nullable
      }
    }
  }

  fn lead(character: char) -> u8 {
    character.encode_utf8(&mut [0; 4]).as_bytes()[0]
  }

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

    let mut literal_bytes = [false; 256];

    for literal in &literals {
      if let Some(&byte) = literal.as_bytes().first() {
        literal_bytes[usize::from(byte)] = true;
      }
    }

    let regex_bytes = regexes
      .iter()
      .map(|(_, regex)| Self::regex_bytes(regex))
      .collect::<Vec<[bool; 256]>>();

    let literal_modes = (0..count)
      .map(|mode| kinds.iter().all(|kind| modes.active(*kind, mode)))
      .collect::<Vec<bool>>();

    let dfas = (0..count)
      .map(|mode| {
        let literals = kinds
          .iter()
          .zip(&literals)
          .filter(|_| literal_modes[mode])
          .map(|(kind, literal)| (*kind, regex_syntax::escape(literal)));

        let regexes = regexes
          .iter()
          .filter(|(kind, _)| modes.active(*kind, mode))
          .map(|(kind, regex)| (*kind, regex.as_str().to_owned()));

        ModeDfa::new(
          &literals
            .chain(regexes)
            .collect::<Vec<(SyntaxKind, String)>>(),
        )
      })
      .collect();

    Ok(Self {
      active: (0..count)
        .map(|mode| {
          (0..256)
            .map(|byte| {
              regexes
                .iter()
                .enumerate()
                .filter(|(index, (kind, _))| {
                  modes.active(*kind, mode) && regex_bytes[*index][byte]
                })
                .map(|(index, _)| index)
                .collect()
            })
            .collect()
        })
        .collect(),
      dfas,
      kinds,
      literal_bytes,
      literal_modes,
      literals: AhoCorasick::builder()
        .match_kind(aho_corasick::MatchKind::LeftmostLongest)
        .start_kind(aho_corasick::StartKind::Anchored)
        .build(literals)?,
      regexes,
    })
  }

  fn regex_bytes(regex: &TokenRegex) -> [bool; 256] {
    let Ok(hir) = regex_syntax::parse(regex.as_str()) else {
      return [true; 256];
    };

    let mut bytes = [false; 256];

    Self::first_bytes(&hir, &mut bytes);

    bytes
  }

  pub(crate) fn scan(
    &self,
    text: &str,
    mode: usize,
  ) -> (Option<(SyntaxKind, usize)>, usize) {
    if let Some(dfa) = &self.dfas[mode]
      && let Ok(scanned) = dfa.scan(text)
    {
      return scanned;
    }

    (self.search(text, mode), text.len() + 1)
  }

  fn search(&self, text: &str, mode: usize) -> Option<(SyntaxKind, usize)> {
    let byte = usize::from(*text.as_bytes().first()?);

    let literal = if self.literal_modes[mode] && self.literal_bytes[byte] {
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

    let regex = self.active[mode][byte]
      .iter()
      .map(|i| (*i, &self.regexes[*i]))
      .filter_map(|(i, (kind, regex))| {
        let length = regex.match_length(text)?;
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

  pub(crate) fn tables(&self) -> Option<Vec<DfaTable>> {
    self.dfas.iter().map(|dfa| dfa.as_ref()?.table()).collect()
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    hegel::{TestCase, generators},
    std::sync::LazyLock,
  };

  static LANGUAGES: LazyLock<Vec<(Language, &str)>> = LazyLock::new(|| {
    [
      (
        include_str!("../../../examples/graphql.langue"),
        include_str!("../../../examples/graphql.graphql"),
      ),
      (
        include_str!("../../../examples/json.langue"),
        include_str!("../../../examples/json.json"),
      ),
      (
        include_str!("../../../examples/just.langue"),
        include_str!("../../../examples/just.just"),
      ),
      (
        include_str!("../../../examples/langue.langue"),
        include_str!("../../../examples/lua.langue"),
      ),
      (
        include_str!("../../../examples/lua.langue"),
        include_str!("../../../examples/lua.lua"),
      ),
      (
        include_str!("../../../examples/modules.langue"),
        include_str!("../../../examples/modules.mod"),
      ),
    ]
    .into_iter()
    .map(|(grammar, sample)| (grammar.parse::<Language>().unwrap(), sample))
    .collect()
  });

  #[test]
  fn first_bytes() {
    #[track_caller]
    fn case(regex: &str, expected: &[u8]) {
      let bytes = Scanner::regex_bytes(&TokenRegex::new(regex).unwrap());

      assert_eq!(
        (0..=u8::MAX)
          .filter(|byte| bytes[usize::from(*byte)])
          .collect::<Vec<u8>>(),
        expected,
      );
    }

    case("", b"");
    case("foo", b"f");
    case("foo|bar", b"bf");
    case("(foo)", b"f");
    case("f?b", b"bf");
    case("f*", b"f");
    case(r"\bfoo", b"f");
    case("[a-c]", b"abc");
    case("(?-u:[a-c])", b"abc");
    case("é", &[0xC3]);
  }

  #[hegel::test]
  fn dfa_matches_search(tc: TestCase) {
    let (language, sample) = &LANGUAGES[tc.draw(
      generators::integers::<usize>()
        .min_value(0)
        .max_value(LANGUAGES.len() - 1),
    )];

    let text = if tc.draw(generators::booleans()) {
      tc.draw(generators::text())
    } else {
      let start = tc.draw(generators::sampled_from(
        sample
          .char_indices()
          .map(|(index, _)| index)
          .collect::<Vec<usize>>(),
      ));

      sample[start..].to_owned()
    };

    let scanner = &language.scanner;

    for (mode, dfa) in scanner.dfas.iter().enumerate() {
      if let Some(dfa) = dfa
        && let Ok((found, _)) = dfa.scan(&text)
      {
        assert_eq!(found, scanner.search(&text, mode));
      }
    }
  }

  #[hegel::test]
  fn regexes_match_from_first_bytes(tc: TestCase) {
    let (language, sample) = &LANGUAGES[tc.draw(
      generators::integers::<usize>()
        .min_value(0)
        .max_value(LANGUAGES.len() - 1),
    )];

    let text = if tc.draw(generators::booleans()) {
      tc.draw(generators::text())
    } else {
      let start = tc.draw(generators::sampled_from(
        sample
          .char_indices()
          .map(|(index, _)| index)
          .collect::<Vec<usize>>(),
      ));

      sample[start..].to_owned()
    };

    for (_, regex) in &language.scanner.regexes {
      if regex.match_length(&text).is_some_and(|length| length > 0) {
        assert!(Scanner::regex_bytes(regex)[usize::from(text.as_bytes()[0])]);
      }
    }
  }
}
