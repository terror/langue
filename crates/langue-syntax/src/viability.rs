use super::*;

pub struct Viability<'a> {
  dfas: HashMap<SyntaxKind, (dense::DFA<Vec<u32>>, StateID)>,
  language: &'a Language,
}

impl<'a> Viability<'a> {
  fn accepts(
    &self,
    prefix: &str,
    lexemes: &[Lexeme],
    start: usize,
    kind: SyntaxKind,
  ) -> bool {
    let language = self.language;

    let (text, lexemes) = if language.trivia(kind) {
      (&prefix[..start], lexemes.to_vec())
    } else {
      let token = Lexeme {
        kind,
        range: start..prefix.len(),
      };

      (prefix, lexemes.iter().cloned().chain([token]).collect())
    };

    let lexemes = if language.layouts.is_empty() {
      lexemes
    } else {
      let lexemes = lexemes
        .into_iter()
        .filter(|lexeme| !lexeme.range.is_empty())
        .collect::<Vec<Lexeme>>();

      Indenter::layout(language, text, &lexemes)
    };

    Interpreter::new(
      language,
      text,
      lexemes,
      language.entry,
      Builder::silent(),
      (),
    )
    .errors()
    .iter()
    .all(|error| error.range.start >= text.len())
  }

  fn extends(&self, kind: SyntaxKind, pattern: &Pattern, tail: &str) -> bool {
    let Pattern::Regex(_) = pattern else {
      return matches!(pattern, Pattern::Literal(literal) if literal.starts_with(tail));
    };

    let Some((dfa, start)) = self.dfas.get(&kind) else {
      return true;
    };

    let mut state = *start;

    for &byte in tail.as_bytes() {
      state = dfa.next_state(state, byte);

      if dfa.is_quit_state(state) {
        return true;
      }

      if dfa.is_dead_state(state) {
        return false;
      }
    }

    dfa.is_match_state(dfa.next_eoi_state(state))
      || (0..=u8::MAX)
        .any(|byte| !dfa.is_dead_state(dfa.next_state(state, byte)))
  }

  fn modes(&self, lexemes: &[Lexeme]) -> Vec<usize> {
    let mut stack = vec![0];

    let mut modes = Vec::with_capacity(lexemes.len());

    for lexeme in lexemes {
      modes.push(stack.last().copied().unwrap_or_default());
      self.language.transition(&mut stack, lexeme.kind);
    }

    modes
  }

  #[must_use]
  pub fn new(language: &'a Language) -> Self {
    let dfas = language
      .patterns
      .iter()
      .filter_map(|(kind, pattern)| {
        let Pattern::Regex(regex) = pattern else {
          return None;
        };

        let dfa = dense::Builder::new()
          .configure(
            dense::Config::new()
              .match_kind(MatchKind::All)
              .start_kind(StartKind::Anchored)
              .unicode_word_boundary(true),
          )
          .build(regex.as_str())
          .ok()?;

        let start = dfa
          .start_state(&start::Config::new().anchored(Anchored::Yes))
          .ok()?;

        Some((*kind, (dfa, start)))
      })
      .collect();

    Self { dfas, language }
  }

  #[must_use]
  pub fn viable(&self, prefix: &str) -> bool {
    let mut lexemes = self.language.lex(prefix);

    while lexemes.last().is_some_and(|lexeme| {
      lexeme.range == (prefix.len()..prefix.len())
        && self
          .language
          .layouts
          .values()
          .any(|kind| *kind == lexeme.kind)
    }) {
      lexemes.pop();
    }

    let Some(anchor) = lexemes
      .iter()
      .position(|lexeme| lexeme.kind == SyntaxKind::ERROR_TOKEN)
      .or(lexemes.len().checked_sub(1))
    else {
      return true;
    };

    let modes = self.modes(&lexemes[..=anchor]);

    (0..=anchor)
      .rev()
      .filter(|index| !lexemes[*index].range.is_empty())
      .any(|index| {
        self.viable_at(
          prefix,
          &lexemes[..index],
          lexemes[index].range.start,
          modes[index],
        )
      })
  }

  fn viable_at(
    &self,
    prefix: &str,
    lexemes: &[Lexeme],
    start: usize,
    mode: usize,
  ) -> bool {
    let tail = &prefix[start..];

    self.language.patterns.iter().any(|(kind, pattern)| {
      self.language.modes.active(*kind, mode)
        && self.extends(*kind, pattern, tail)
        && self.accepts(prefix, lexemes, start, *kind)
    })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn viable() {
    #[track_caller]
    fn case(prefix: &str, expected: bool) {
      let language = r#"
        grammar foo;
        token bar = /[a-z]+/;
        token baz = /"[a-z]*"/;
        token qux = /[0-9]+( [0-9]+)*!/;
        token quux = /[0-9]+/;
        trivia space = /\s+/;
        Qux = Quux*;
        Quux = 'let' bar '=' (bar | baz | qux) ';' | 'do' '{' Qux '}';
      "#
      .parse::<Language>()
      .unwrap();

      assert_eq!(
        Viability::new(&language).viable(prefix),
        expected,
        "{prefix:?}",
      );
    }

    case("", true);
    case(" ", true);
    case("le", true);
    case("x", false);
    case("let a =", true);
    case("let a = b", true);
    case("let a = \"fo", true);
    case("let a = \"fo\" ;", true);
    case("let a = ;", false);
    case("let a == b", false);
    case("do { let a = b; ", true);
    case("do { } }", false);
    case("let a = \"F", false);
    case("let a = 1 2 3", true);
    case("let a = 1 2 3!", true);
    case("let a = 1 2 3 a", false);
  }

  #[test]
  fn layout() {
    #[track_caller]
    fn case(prefix: &str, expected: bool) {
      let language = r"
        grammar foo;
        layout indent: indent;
        layout dedent: dedent;
        layout newline: newline;
        token bar = /[a-z]+/;
        token baz = /#[a-z]*!!/;
        trivia space = /[ \n]+/;
        trivia qux = /#[a-z]*/;
        Baz = Qux*;
        Qux =
          | baz newline
          | bar ':' newline indent Qux+ dedent
          | bar '==' bar newline
          | 'let' bar '=' bar newline;
      "
      .parse::<Language>()
      .unwrap();

      assert_eq!(
        Viability::new(&language).viable(prefix),
        expected,
        "{prefix:?}",
      );
    }

    case("a:\n  b:\n    c =", true);
    case("a:\n  b:\n    c = d", false);
    case(" a", false);
    case("#a!", true);
    case("#a#b!", false);
  }
}
