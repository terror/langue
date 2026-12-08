use super::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Fixture {
  pub cases: Vec<Case>,
  text: String,
}

impl Fixture {
  #[must_use]
  pub fn bless(&self, language: &Language) -> String {
    self.bless_with(language, &())
  }

  #[must_use]
  pub fn bless_with(&self, language: &Language, hooks: &impl Hooks) -> String {
    let edits = self
      .cases
      .iter()
      .flat_map(|case| {
        let (mut edits, missing) = case.bless(language, hooks);

        if let Some(diagnostics) = missing {
          edits.push((
            case.end..case.end,
            format!("\n--- diagnostics\n{diagnostics}"),
          ));
        }

        edits
      })
      .collect::<Vec<(Range<usize>, String)>>();

    let mut text = self.text.clone();

    for (range, replacement) in edits.into_iter().rev() {
      if range.start == self.text.len()
        && !self.text.ends_with('\n')
        && !replacement.is_empty()
      {
        text.replace_range(range, &format!("\n{replacement}"));
      } else {
        text.replace_range(range, &replacement);
      }
    }

    text
  }

  fn content(text: &str, header: &Range<usize>, end: usize) -> Range<usize> {
    let start = text[header.end..end]
      .find('\n')
      .map_or(end, |newline| header.end + newline + 1);

    let mut content = start..start;

    let mut offset = start;

    for line in text[start..end].split_inclusive('\n') {
      offset += line.len();

      if !line.trim().is_empty() {
        content.end = offset;
      }
    }

    content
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

      let content = Self::content(text, range, end);

      let body = text[content.clone()]
        .lines()
        .flat_map(|line| [line, "\n"])
        .collect::<String>();

      match header {
        Header::Case(name) => {
          if name.is_empty() {
            diagnostics
              .push(Diagnostic::new("missing case name", range.clone()));
          }

          cases.push(Case {
            diagnostics: None,
            end: content.end,
            format: None,
            name: (*name).into(),
            source: body,
            spans: Vec::new(),
            tree: None,
          });
        }
        Header::Section(section) => {
          let Some(case) = cases.last_mut() else {
            diagnostics
              .push(Diagnostic::new("expected `=== <name>`", range.clone()));
            continue;
          };

          case.end = content.end;

          let slot = case.section(*section);

          if slot.is_some() {
            diagnostics.push(Diagnostic::new(
              format!("duplicate section `{section}`"),
              range.clone(),
            ));
            continue;
          }

          *slot = Some(body);

          case.spans.push((*section, content));
        }
        Header::Unknown(name) => diagnostics.push(Diagnostic::new(
          format!(
            "unknown section `{name}`, expected `tree`, `format` or `diagnostics`"
          ),
          range.clone(),
        )),
      }
    }

    if diagnostics.is_empty() {
      Ok(Self {
        cases,
        text: text.into(),
      })
    } else {
      Err(diagnostics)
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, indoc::indoc, pretty_assertions::assert_eq};

  #[test]
  fn bless() {
    #[track_caller]
    fn case(fixture: &str, expected: &str) {
      let language =
        r"grammar foo; token bar = /[a-z]+/; trivia baz = /\s+/; Qux = bar*;"
          .parse::<Language>()
          .unwrap();

      assert_eq!(
        fixture.parse::<Fixture>().unwrap().bless(&language),
        expected,
      );
    }

    case(
      indoc! {"
        === foo
        a  b

        --- format
        c


        --- tree

        === bar
        a
      "},
      indoc! {r#"
        === foo
        a  b

        --- format
        a b


        --- tree
        ROOT@0..5
          Qux@0..4
            bar@0..1 "a"
            baz@1..3 "  "
            bar@3..4 "b"
          baz@4..5 "\n"

        === bar
        a
      "#},
    );

    case(
      "=== foo\nA\n--- diagnostics\nbar\n--- format",
      indoc! {"
        === foo
        A
        --- diagnostics
        1:1: error: expected one of `bar`, end of file, found `A`
        --- format
        1:1: error: expected one of `bar`, end of file, found `A`
      "},
    );

    case(
      "=== foo\nA",
      indoc! {"
        === foo
        A

        --- diagnostics
        1:1: error: expected one of `bar`, end of file, found `A`
      "},
    );
  }

  #[test]
  fn bless_with() {
    struct Foo;

    impl Hooks for Foo {
      fn validate(
        &self,
        _semantics: &Semantics,
        diagnostics: &mut Vec<Diagnostic>,
      ) {
        diagnostics.push(Diagnostic::warning("bar", 0..1));
      }
    }

    let language = r"grammar foo; trivia bar = /\s+/; Baz = 'a';"
      .parse::<Language>()
      .unwrap();

    assert_eq!(
      indoc! {"
        === foo
        a
      "}
      .parse::<Fixture>()
      .unwrap()
      .bless_with(&language, &Foo),
      indoc! {"
        === foo
        a

        --- diagnostics
        1:1: warning: bar
      "},
    );
  }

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
      "=== foo\n--- bar\n",
      &[Diagnostic::new(
        "unknown section `bar`, expected `tree`, `format` or `diagnostics`",
        8..15,
      )],
    );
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
      .unwrap()
      .cases,
      [
        Case {
          diagnostics: Some("quux\n".into()),
          end: 66,
          format: Some(String::new()),
          name: "foo".into(),
          source: "bar\n  baz\n".into(),
          spans: vec![
            (Section::Tree, 29..33),
            (Section::Format, 45..45),
            (Section::Diagnostics, 61..66),
          ],
          tree: Some("qux\n".into()),
        },
        Case {
          diagnostics: None,
          end: 74,
          format: None,
          name: "bob".into(),
          source: String::new(),
          spans: Vec::new(),
          tree: None,
        },
      ],
    );
  }
}
