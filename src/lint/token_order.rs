use super::*;

define_lint! {
  TokenOrderLint {
    severity: Warning,
  }
}

const LIMIT: usize = 10_000;

type Dfa = dense::DFA<Vec<u32>>;

#[derive(Clone, Copy)]
enum Search {
  Both,
  Later,
}

impl Search {
  fn accepts(self, earlier: bool, later: bool) -> bool {
    match self {
      Self::Both => earlier && later,
      Self::Later => !earlier && later,
    }
  }

  fn live(self, earlier: bool, later: bool) -> bool {
    match self {
      Self::Both => earlier && later,
      Self::Later => later,
    }
  }
}

enum Outcome {
  Found(Vec<u8>),
  Missing,
  Unknown,
}

impl TokenOrderLint {
  fn dfa(regex: &str) -> Option<Dfa> {
    dense::Builder::new()
      .configure(
        dense::Config::new()
          .dfa_size_limit(Some(1 << 20))
          .match_kind(MatchKind::All)
          .start_kind(StartKind::Anchored),
      )
      .build(regex)
      .ok()
  }

  fn run(context: &Context) -> Vec<Diagnostic> {
    let tokens = context
      .grammar()
      .tokens
      .iter()
      .filter(|token| !token.annotations.has(AnnotationKind::Mode))
      .filter_map(|token| Some((token, Self::dfa(token.regex.contents())?)))
      .collect::<Vec<(&TokenDeclaration, Dfa)>>();

    let mut diagnostics = Vec::new();

    for (i, (later, later_dfa)) in tokens.iter().enumerate() {
      for (earlier, earlier_dfa) in &tokens[..i] {
        let Some(example) = Self::shadowed(earlier_dfa, later_dfa) else {
          continue;
        };

        diagnostics.push(
          Diagnostic::new(
            format!(
              "token `{}` never matches, because earlier token `{}` matches the same text, such as `{example}`",
              later.name.text, earlier.name.text,
            ),
            later.name.range(),
          )
          .label("earlier token", earlier.name.range())
          .help(format!(
            "when tokens match text of the same length, the one declared first wins; declare `{}` before `{}`, or remove it",
            later.name.text, earlier.name.text,
          )),
        );

        break;
      }
    }

    diagnostics
  }

  fn search(earlier: &Dfa, later: &Dfa, search: Search) -> Outcome {
    let config = start::Config::new().anchored(Anchored::Yes);

    let (Ok(earlier_start), Ok(later_start)) =
      (earlier.start_state(&config), later.start_state(&config))
    else {
      return Outcome::Unknown;
    };

    let bytes = (0..0x80)
      .filter(|&byte| {
        byte == 0
          || earlier.byte_classes().get(byte)
            != earlier.byte_classes().get(byte - 1)
          || later.byte_classes().get(byte)
            != later.byte_classes().get(byte - 1)
      })
      .collect::<Vec<u8>>();

    let start = (earlier_start, later_start);

    let mut paths = HashMap::from([(start, Vec::new())]);

    let mut queue = VecDeque::from([start]);

    while let Some(state) = queue.pop_front() {
      let path = paths[&state].clone();

      let matched = search.accepts(
        earlier.is_match_state(earlier.next_eoi_state(state.0)),
        later.is_match_state(later.next_eoi_state(state.1)),
      );

      if matched && !path.is_empty() {
        return Outcome::Found(path);
      }

      for &byte in &bytes {
        let next = (
          earlier.next_state(state.0, byte),
          later.next_state(state.1, byte),
        );

        let live = search
          .live(!earlier.is_dead_state(next.0), !later.is_dead_state(next.1));

        if !live || paths.contains_key(&next) {
          continue;
        }

        if paths.len() == LIMIT {
          return Outcome::Unknown;
        }

        let mut path = path.clone();
        path.push(byte);
        paths.insert(next, path);
        queue.push_back(next);
      }
    }

    Outcome::Missing
  }

  fn shadowed(earlier: &Dfa, later: &Dfa) -> Option<String> {
    let Outcome::Found(example) = Self::search(earlier, later, Search::Both)
    else {
      return None;
    };

    let Outcome::Missing = Self::search(earlier, later, Search::Later) else {
      return None;
    };

    String::from_utf8(example).ok()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn reachable() {
    #[track_caller]
    fn case(text: &str) {
      AnalyzerTest::new(text).run();
    }

    case(
      "grammar foo; token bar = /[0-9]+/; token baz = /[a-z0-9]+/; Qux = bar baz;",
    );
    case(
      "grammar foo; token bar = /[0-9]+/; token baz = /[a-z]+/; Qux = bar baz;",
    );
    case(
      "grammar foo; token bar = /[a-z0-9]+/; token baz = /-?[0-9]+/; Qux = bar baz;",
    );
  }

  #[test]
  fn unreachable() {
    #[track_caller]
    fn case(text: &str, example: &str, range: Range<usize>) {
      AnalyzerTest::new(text)
        .warning(
          &format!("token `baz` never matches, because earlier token `bar` matches the same text, such as `{example}`"),
          range,
        )
        .label("earlier token", 19..22)
        .help("when tokens match text of the same length, the one declared first wins; declare `baz` before `bar`, or remove it")
        .run();
    }

    case(
      "grammar foo; token bar = /[a-z0-9]+/; token baz = /[0-9]+/; Qux = bar baz;",
      "0",
      44..47,
    );
    case(
      "grammar foo; token bar = /[a-z]+/; token baz = /[a-z]+/; Qux = bar baz;",
      "a",
      41..44,
    );
  }
}
