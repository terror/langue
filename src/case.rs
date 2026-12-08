use super::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Case {
  pub diagnostics: Option<String>,
  pub(crate) end: usize,
  pub format: Option<String>,
  pub name: String,
  pub source: String,
  pub(crate) spans: Vec<(Section, Range<usize>)>,
  pub tree: Option<String>,
}

impl Case {
  fn analyze(language: &Language, hooks: &impl Hooks, text: &str) -> Analysis {
    let mut analysis = Analysis::new(language, text);

    hooks.validate(&analysis.parse.syntax(), &mut analysis.diagnostics);

    analysis
  }

  pub(crate) fn bless(
    &self,
    language: &Language,
    hooks: &impl Hooks,
  ) -> Vec<(Range<usize>, String)> {
    let analysis = Self::analyze(language, hooks, &self.source);

    let diagnostics = render(&self.source, &analysis.diagnostics);

    let mut edits = self
      .spans
      .iter()
      .map(|(section, range)| {
        let actual = match section {
          Section::Diagnostics => diagnostics.clone(),
          Section::Format => match format(language, &self.source) {
            Ok(formatted) => formatted,
            Err(errors) => render(&self.source, &errors),
          },
          Section::Tree => language.tree(&analysis.parse).to_string(),
        };

        (range.clone(), actual)
      })
      .collect::<Vec<(Range<usize>, String)>>();

    if self.diagnostics.is_none() && !diagnostics.is_empty() {
      edits.push((
        self.end..self.end,
        format!("\n--- diagnostics\n{diagnostics}"),
      ));
    }

    edits
  }

  fn diagnostics(&self, analysis: &Analysis) -> Option<Failure> {
    let actual = render(&self.source, &analysis.diagnostics);

    let expected = self.diagnostics.clone().unwrap_or_default();

    (actual != expected).then_some(Failure::Diagnostics { actual, expected })
  }

  fn find_markers(
    &self,
    language: &Language,
    root: &SyntaxNode,
    lines: &[Range<usize>],
  ) -> Vec<(usize, Result<Marker<'_>, String>)> {
    root
      .descendants_with_tokens()
      .filter_map(NodeOrToken::into_token)
      .filter(|token| language.trivia(token.kind()))
      .filter_map(|token| {
        let range = Range::<usize>::from(token.text_range());

        let line = lines.partition_point(|line| line.end < range.start);

        let bounds = lines.get(line)?;

        let before = &self.source[bounds.start..range.start];

        let after = self.source.get(range.end..bounds.end)?;

        if !before.trim().is_empty() || !after.trim().is_empty() {
          return None;
        }

        Marker::parse(&self.source[range], line, before.chars().count())
          .map(|marker| (line, marker))
      })
      .collect()
  }

  fn format(&self, language: &Language, parse: &Parse) -> Vec<Failure> {
    let formatted = match format(language, &self.source) {
      Ok(formatted) => formatted,
      Err(diagnostics) => {
        return self
          .unformattable(parse, &diagnostics)
          .into_iter()
          .collect();
      }
    };

    [
      self.formatted(&formatted),
      Self::idempotence(language, &formatted),
      self.tokens(language, &formatted),
    ]
    .into_iter()
    .flatten()
    .collect()
  }

  fn formatted(&self, formatted: &str) -> Option<Failure> {
    let expected = self.format.as_ref()?;

    (expected != formatted).then(|| Failure::Format {
      actual: formatted.into(),
      expected: expected.clone(),
    })
  }

  fn idempotence(language: &Language, formatted: &str) -> Option<Failure> {
    let actual = match format(language, formatted) {
      Ok(again) => again,
      Err(diagnostics) => render(formatted, &diagnostics),
    };

    (actual != formatted).then(|| Failure::Idempotence {
      actual,
      expected: formatted.into(),
    })
  }

  fn lossless(&self, parse: &Parse) -> Option<Failure> {
    let actual = parse.green.to_string();

    (actual != self.source).then(|| Failure::Lossless {
      actual,
      expected: self.source.clone(),
    })
  }

  fn markers(&self, language: &Language, parse: &Parse) -> Vec<Failure> {
    let lines = lines(&self.source);

    let root = parse.syntax();

    let markers = self.find_markers(language, &root, &lines);

    let annotated = markers
      .iter()
      .map(|(line, _)| *line)
      .collect::<HashSet<usize>>();

    let index = Index::new(language, parse);

    let mut failures = Vec::new();

    let mut labels = HashMap::new();

    let mut references = Vec::new();

    for (line, marker) in &markers {
      let marker = match marker {
        Ok(marker) => marker,
        Err(message) => {
          failures.push(Failure::Marker {
            message: message.clone(),
          });
          continue;
        }
      };

      let target = (0..*line)
        .rev()
        .find(|line| !annotated.contains(line))
        .and_then(|target| {
          self.target(language, &root, &lines[target], marker)
        });

      let Some(range) = target else {
        failures.push(Failure::Marker {
          message: format!(
            "marker at {}:{} does not point at a token",
            line + 1,
            marker.column + 1,
          ),
        });
        continue;
      };

      let position = Position::new(&self.source, range.start);

      match marker.occurrence {
        Occurrence::Definition => {
          let Some(definition) = index
            .definitions
            .iter()
            .position(|definition| definition.range == range)
          else {
            failures.push(Failure::Marker {
              message: format!("expected definition at {position}"),
            });
            continue;
          };

          if let Some(label) = marker.label
            && labels.insert(label, definition).is_some()
          {
            failures.push(Failure::Marker {
              message: format!("duplicate label `{label}`"),
            });
          }
        }
        Occurrence::Reference => {
          let Some(reference) = index
            .references
            .iter()
            .find(|reference| reference.range == range)
          else {
            failures.push(Failure::Marker {
              message: format!("expected reference at {position}"),
            });
            continue;
          };

          if let Some(label) = marker.label {
            references.push((label, reference.resolved, position));
          }
        }
      }
    }

    for (label, resolved, position) in references {
      let Some(definition) = labels.get(label) else {
        failures.push(Failure::Marker {
          message: format!("undefined label `{label}`"),
        });
        continue;
      };

      if resolved != Some(*definition) {
        failures.push(Failure::Marker {
          message: format!(
            "expected reference at {position} to resolve to `{label}`"
          ),
        });
      }
    }

    failures
  }

  #[must_use]
  pub fn run(&self, language: &Language) -> Vec<Failure> {
    self.run_with(language, &())
  }

  #[must_use]
  pub fn run_with(
    &self,
    language: &Language,
    hooks: &impl Hooks,
  ) -> Vec<Failure> {
    let analysis = Self::analyze(language, hooks, &self.source);

    let mut failures = Vec::new();

    failures.extend(self.lossless(&analysis.parse));
    failures.extend(self.tree(language, &analysis.parse));
    failures.extend(self.diagnostics(&analysis));
    failures.extend(self.format(language, &analysis.parse));
    failures.extend(self.markers(language, &analysis.parse));

    failures
  }

  pub(crate) fn section(&mut self, section: Section) -> &mut Option<String> {
    match section {
      Section::Diagnostics => &mut self.diagnostics,
      Section::Format => &mut self.format,
      Section::Tree => &mut self.tree,
    }
  }

  fn target(
    &self,
    language: &Language,
    root: &SyntaxNode,
    line: &Range<usize>,
    marker: &Marker,
  ) -> Option<Range<usize>> {
    let offsets = self.source[line.clone()]
      .char_indices()
      .map(|(offset, _)| line.start + offset)
      .collect::<Vec<usize>>();

    let start = *offsets.get(marker.column)?;

    let end = *offsets.get(marker.column + marker.carets - 1)?;

    let token = root
      .token_at_offset(TextSize::try_from(start).ok()?)
      .right_biased()?;

    let range = Range::<usize>::from(token.text_range());

    (!language.trivia(token.kind()) && end < range.end).then_some(range)
  }

  fn tokens(&self, language: &Language, formatted: &str) -> Option<Failure> {
    let expected = tokens(language, &self.source);

    let actual = tokens(language, formatted);

    (actual != expected).then_some(Failure::Tokens { actual, expected })
  }

  fn tree(&self, language: &Language, parse: &Parse) -> Option<Failure> {
    let expected = self.tree.as_ref()?;

    let actual = language.tree(parse).to_string();

    (actual != *expected).then(|| Failure::Tree {
      actual,
      expected: expected.clone(),
    })
  }

  fn unformattable(
    &self,
    parse: &Parse,
    diagnostics: &[Diagnostic],
  ) -> Option<Failure> {
    let actual = render(&self.source, diagnostics);

    match &self.format {
      Some(expected) => Some(Failure::Format {
        actual,
        expected: expected.clone(),
      }),
      None if parse.errors.is_empty() => Some(Failure::Unformattable {
        diagnostics: actual,
      }),
      None => None,
    }
  }
}

fn lines(text: &str) -> Vec<Range<usize>> {
  let mut start = 0;

  text
    .split_inclusive('\n')
    .map(|line| {
      let range = start..start + line.trim_end_matches(['\n', '\r']).len();
      start += line.len();
      range
    })
    .collect()
}

fn render(text: &str, diagnostics: &[Diagnostic]) -> String {
  diagnostics
    .iter()
    .map(|diagnostic| format!("{}\n", diagnostic.display(text)))
    .collect::<Vec<String>>()
    .concat()
}

fn tokens(language: &Language, text: &str) -> String {
  language
    .lex(text)
    .into_iter()
    .map(|lexeme| (lexeme.kind, &text[lexeme.range]))
    .filter(|(kind, token)| !language.trivia(*kind) || !token.trim().is_empty())
    .map(|(kind, token)| format!("{} {token:?}\n", language.name(kind)))
    .collect::<Vec<String>>()
    .concat()
}

#[cfg(test)]
mod tests {
  use {super::*, indoc::indoc, pretty_assertions::assert_eq};

  #[test]
  fn markers() {
    #[track_caller]
    fn case(fixture: &str, expected: &[&str]) {
      let language = r"
        grammar foo;
        kind bar: sequential;
        token baz = /[a-z]+/;
        trivia space = /\s+/;
        trivia comment = /#[^\n]*/;
        Qux = (Let | Use)*;
        Let = 'let' baz @def(bar) ';';
        Use = 'use' baz @ref(bar) ';';
      "
      .parse::<Language>()
      .unwrap();

      let fixture = fixture.parse::<Fixture>().unwrap();

      assert_eq!(
        fixture.cases[0].run(&language),
        expected
          .iter()
          .map(|message| Failure::Marker {
            message: (*message).into(),
          })
          .collect::<Vec<Failure>>(),
      );
    }

    case(
      indoc! {"
        === foo
        let a;
        #   ^ def a
        let b;
        #   ^ def b
        use a;
        #   ^ ref a
        #   ^ ref
      "},
      &[],
    );

    case(
      indoc! {"
        === foo
        let a;
        #   ^ ref
        #  ^ def
        use a;
        #   ^ ref b
        #   ^ def
        let c;
        #   ^ def c
        #   ^ def c
        let d;
        use d;
        #   ^ ref c
        let e;
        #   ^^ def
        #   ^ deff
      "},
      &[
        "expected reference at 1:5",
        "marker at 3:4 does not point at a token",
        "expected definition at 4:5",
        "duplicate label `c`",
        "marker at 14:5 does not point at a token",
        "malformed marker at 15:5: expected `def` or `ref`, found `deff`",
        "undefined label `b`",
        "expected reference at 11:5 to resolve to `c`",
      ],
    );
  }

  #[test]
  fn run() {
    #[track_caller]
    fn case(fixture: &str, expected: &[Failure]) {
      let language =
        r"grammar foo; token bar = /[a-z]+/; trivia baz = /\s+/; Qux = bar*;"
          .parse::<Language>()
          .unwrap();

      let fixture = fixture.parse::<Fixture>().unwrap();

      assert_eq!(fixture.cases[0].run(&language), expected);
    }

    case(
      indoc! {r#"
        === foo
        a  b
        --- tree
        ROOT@0..5
          Qux@0..4
            bar@0..1 "a"
            baz@1..3 "  "
            bar@3..4 "b"
          baz@4..5 "\n"
        --- format
        a b
      "#},
      &[],
    );

    case(
      indoc! {"
        === foo
        a
        --- tree
        --- format
        b
      "},
      &[
        Failure::Tree {
          actual: indoc! {r#"
            ROOT@0..2
              Qux@0..1
                bar@0..1 "a"
              baz@1..2 "\n"
          "#}
          .into(),
          expected: String::new(),
        },
        Failure::Format {
          actual: "a\n".into(),
          expected: "b\n".into(),
        },
      ],
    );

    case(
      indoc! {"
        === foo
        A
      "},
      &[Failure::Diagnostics {
        actual: "1:1: error: expected one of `bar`, end of file, found `A`\n"
          .into(),
        expected: String::new(),
      }],
    );

    case(
      indoc! {"
        === foo
        A
        --- format
        a
        --- diagnostics
        1:1: error: expected one of `bar`, end of file, found `A`
      "},
      &[Failure::Format {
        actual: "1:1: error: expected one of `bar`, end of file, found `A`\n"
          .into(),
        expected: "a\n".into(),
      }],
    );
  }

  #[test]
  fn run_with() {
    struct Foo;

    impl Hooks for Foo {
      fn validate(
        &self,
        _root: &SyntaxNode,
        diagnostics: &mut Vec<Diagnostic>,
      ) {
        diagnostics.push(Diagnostic::warning("bar", 0..1));
      }
    }

    let language = r"grammar foo; trivia bar = /\s+/; Baz = 'a';"
      .parse::<Language>()
      .unwrap();

    let fixture = indoc! {"
      === foo
      a
      --- diagnostics
      1:1: warning: bar
    "}
    .parse::<Fixture>()
    .unwrap();

    assert_eq!(fixture.cases[0].run_with(&language, &Foo), Vec::new());
  }
}
