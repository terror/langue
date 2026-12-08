use super::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Fixture {
  pub cases: Vec<Case>,
}

impl Fixture {
  fn body(text: &str) -> String {
    let lines = text.lines().skip(1).collect::<Vec<&str>>();

    let end = lines
      .iter()
      .rposition(|line| !line.trim().is_empty())
      .map_or(0, |last| last + 1);

    lines[..end].iter().flat_map(|line| [*line, "\n"]).collect()
  }

  fn headers(text: &str) -> Vec<(Header<'_>, Range<usize>)> {
    let mut headers = Vec::new();

    let mut offset = 0;

    for line in text.split_inclusive('\n') {
      let start = offset;

      offset += line.len();

      let line = line.trim_end_matches(['\n', '\r']);

      if let Some(header) = Header::parse(line) {
        headers.push((header, start..start + line.len()));
      }
    }

    headers
  }
}

impl FromStr for Fixture {
  type Err = Vec<Diagnostic>;

  fn from_str(text: &str) -> Result<Self, Self::Err> {
    let headers = Self::headers(text);

    let mut diagnostics = Vec::new();

    let preamble =
      &text[..headers.first().map_or(text.len(), |(_, range)| range.start)];

    if !preamble.trim().is_empty() {
      let start = preamble.len() - preamble.trim_start().len();

      diagnostics.push(Diagnostic::new(
        "expected `=== <name>`",
        start..preamble.trim_end().len(),
      ));
    }

    let mut cases = Vec::<Case>::new();

    for (i, (header, range)) in headers.iter().enumerate() {
      let end = headers
        .get(i + 1)
        .map_or(text.len(), |(_, next)| next.start);

      let body = Self::body(&text[range.start..end]);

      match header {
        Header::Case(name) => {
          if name.is_empty() {
            diagnostics
              .push(Diagnostic::new("missing case name", range.clone()));
          }

          cases.push(Case {
            diagnostics: None,
            format: None,
            name: (*name).into(),
            source: body,
            tree: None,
          });
        }
        Header::Section(section) => {
          let Some(case) = cases.last_mut() else {
            diagnostics
              .push(Diagnostic::new("expected `=== <name>`", range.clone()));
            continue;
          };

          let slot = case.section(*section);

          if slot.is_some() {
            diagnostics.push(Diagnostic::new(
              format!("duplicate section `{section}`"),
              range.clone(),
            ));
            continue;
          }

          *slot = Some(body);
        }
      }
    }

    if diagnostics.is_empty() {
      Ok(Self { cases })
    } else {
      Err(diagnostics)
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, indoc::indoc, pretty_assertions::assert_eq};

  #[test]
  fn errors() {
    #[track_caller]
    fn case(text: &str, expected: &[Diagnostic]) {
      assert_eq!(text.parse::<Fixture>().unwrap_err(), expected);
    }

    case(
      " foo \n=== bar\n",
      &[Diagnostic::new("expected `=== <name>`", 1..4)],
    );
    case(
      "--- tree\n",
      &[Diagnostic::new("expected `=== <name>`", 0..8)],
    );
    case("===\n", &[Diagnostic::new("missing case name", 0..3)]);
    case(
      "=== foo\n--- tree\n--- tree\n",
      &[Diagnostic::new("duplicate section `tree`", 17..25)],
    );
  }

  #[test]
  fn parse() {
    assert_eq!(
      indoc! {"

        === foo
        bar
          baz

        --- tree
        qux

        --- format
        --- diagnostics
        quux
        === bob
      "}
      .parse::<Fixture>()
      .unwrap(),
      Fixture {
        cases: vec![
          Case {
            diagnostics: Some("quux\n".into()),
            format: Some(String::new()),
            name: "foo".into(),
            source: "bar\n  baz\n".into(),
            tree: Some("qux\n".into()),
          },
          Case {
            diagnostics: None,
            format: None,
            name: "bob".into(),
            source: String::new(),
            tree: None,
          },
        ],
      },
    );
  }
}
