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
  pub(crate) fn apply(
    text: &str,
    mut edits: Vec<(Range<usize>, String)>,
  ) -> String {
    edits.sort_by_key(|(range, _)| range.start);

    let mut output = text.to_owned();

    for (range, replacement) in edits.into_iter().rev() {
      if range.start == text.len()
        && !text.ends_with('\n')
        && !replacement.is_empty()
      {
        output.replace_range(range, &format!("\n{replacement}"));
      } else {
        output.replace_range(range, &replacement);
      }
    }

    output
  }

  fn assertions(
    &self,
    language: &Language,
    parse: &Parse,
    index: &Index,
    context: &Context,
  ) -> Assertions<'_> {
    let lines = lines(&self.source);

    let root = parse.syntax();

    let markers = self.find_markers(language, &root, &lines);

    let annotated = markers
      .iter()
      .filter(|comment| !comment.trailing)
      .map(|comment| comment.line)
      .collect::<HashSet<usize>>();

    let inspector =
      LazyCell::new(|| Inspector::new(language, context.sources, context.file));

    let mut assertions = Assertions::new(context.file);

    for MarkerComment {
      line,
      marker,
      trailing,
    } in &markers
    {
      let marker = match marker {
        Ok(marker) => marker,
        Err(message) => {
          assertions.fail(message.clone());
          continue;
        }
      };

      let position = format!("{}:{}", line + 1, marker.column + 1);

      let target = if *trailing {
        Some(&lines[*line])
      } else {
        (0..*line)
          .rev()
          .find(|line| !annotated.contains(line))
          .map(|target| &lines[target])
      };

      let span = target.and_then(|target| self.span(target, marker));

      if marker.carets > 0 && span.is_none() {
        assertions.fail(format!(
          "marker at {position} does not point at the line above it"
        ));
        continue;
      }

      match marker.assertion {
        Assertion::Completion(expected) => {
          if let Some((inspector, offset, at)) =
            self.inspection(&mut assertions, &inspector, span.as_ref())
          {
            assertions.completion(
              expected,
              &inspector.completion(language, offset),
              at,
            );
          }
        }
        Assertion::Definition(label) => {
          if let Some((range, at)) = self.located(
            &mut assertions,
            language,
            &root,
            span.as_ref(),
            &position,
          ) {
            assertions.definition(index, &range, at, label);
          }
        }
        Assertion::Diagnostic {
          code,
          message,
          severity,
        } => {
          let Some(line) = target else {
            assertions
              .fail(format!("marker at {position} has no line above it"));
            continue;
          };

          assertions.diagnostic(
            severity,
            code,
            message,
            line.clone(),
            span,
            position,
          );
        }
        Assertion::Goto(label) => {
          if let Some((inspector, offset, at)) =
            self.inspection(&mut assertions, &inspector, span.as_ref())
          {
            assertions.goto(label, inspector.definition(offset), at);
          }
        }
        Assertion::Help(help) => assertions.help(help, &position),
        Assertion::Highlight(expected) => {
          if let Some((inspector, offset, at)) =
            self.inspection(&mut assertions, &inspector, span.as_ref())
          {
            assertions.highlight(
              expected,
              inspector.highlight(language, offset).as_deref(),
              at,
            );
          }
        }
        Assertion::Hover(expected) => {
          if let Some((inspector, offset, at)) =
            self.inspection(&mut assertions, &inspector, span.as_ref())
          {
            assertions.hover(
              expected,
              inspector.hover(language, offset).as_deref(),
              at,
            );
          }
        }
        Assertion::Label(message) => assertions.label(
          Label {
            file: None,
            message: message.into(),
            range: span.unwrap_or_default(),
          },
          position,
        ),
        Assertion::Reference(label) => {
          if let Some((range, at)) = self.located(
            &mut assertions,
            language,
            &root,
            span.as_ref(),
            &position,
          ) {
            assertions.reference(index, &range, at, label, context.external);
          }
        }
        Assertion::Unresolved => {
          if let Some((range, at)) = self.located(
            &mut assertions,
            language,
            &root,
            span.as_ref(),
            &position,
          ) {
            assertions.unresolved(index, &range, at, context.external);
          }
        }
      }
    }

    assertions
  }

  pub(crate) fn bless(
    &self,
    language: &Language,
    hooks: &impl Hooks,
  ) -> (Vec<(Range<usize>, String)>, Option<String>) {
    let analysis = Analysis::with_hooks(language, &self.source, hooks);

    let (_, unclaimed) =
      self.markers(language, &analysis.parse, &analysis.diagnostics);

    self.blessed(language, &analysis.parse, &unclaimed)
  }

  pub(crate) fn bless_check(
    &self,
    meta: &Language,
    diagnostics: &[Diagnostic],
  ) -> (Vec<(Range<usize>, String)>, Option<String>) {
    let (_, unclaimed) =
      self.markers(meta, &meta.parse(&self.source), diagnostics);

    let diagnostics = render(&self.source, &unclaimed);

    let edits = self
      .spans
      .iter()
      .map(|(_, range)| (range.clone(), diagnostics.clone()))
      .collect();

    let missing = (self.diagnostics.is_none() && !diagnostics.is_empty())
      .then_some(diagnostics);

    (edits, missing)
  }

  pub(crate) fn blessed(
    &self,
    language: &Language,
    parse: &Parse,
    unclaimed: &[Diagnostic],
  ) -> (Vec<(Range<usize>, String)>, Option<String>) {
    let diagnostics = render(&self.source, unclaimed);

    let edits = self
      .spans
      .iter()
      .map(|(section, range)| {
        let actual = match section {
          Section::Diagnostics => diagnostics.clone(),
          Section::Format => match format(language, &self.source) {
            Ok(formatted) => formatted,
            Err(errors) => render(&self.source, &errors),
          },
          Section::Tree => language.tree(parse).to_string(),
        };

        (range.clone(), actual)
      })
      .collect::<Vec<(Range<usize>, String)>>();

    let missing = (self.diagnostics.is_none() && !diagnostics.is_empty())
      .then_some(diagnostics);

    (edits, missing)
  }

  pub(crate) fn check(
    &self,
    meta: &Language,
    diagnostics: &[Diagnostic],
  ) -> Vec<Failure> {
    let (markers, unclaimed) =
      self.markers(meta, &meta.parse(&self.source), diagnostics);

    self
      .diagnostics(&unclaimed)
      .into_iter()
      .chain(markers)
      .collect()
  }

  fn diagnostics(&self, diagnostics: &[Diagnostic]) -> Option<Failure> {
    let actual = render(&self.source, diagnostics);

    let expected = self.diagnostics.clone().unwrap_or_default();

    (actual != expected).then_some(Failure::Diagnostics { actual, expected })
  }

  fn failures(
    &self,
    language: &Language,
    parse: &Parse,
    markers: Vec<Failure>,
    unclaimed: &[Diagnostic],
  ) -> Vec<Failure> {
    let mut failures = Vec::new();

    failures.extend(self.lossless(parse));
    failures.extend(self.tree(language, parse));
    failures.extend(self.diagnostics(unclaimed));
    failures.extend(self.format(language, parse));
    failures.extend(markers);

    failures
  }

  pub(crate) fn files(
    language: &Language,
    hooks: &impl Hooks,
    cases: &[(&str, &Self)],
  ) -> Vec<Outcome> {
    let mut project = Project::new(language, |base: &String, path| {
      let mut components = base.split('/').collect::<Vec<&str>>();

      components.pop();

      if path.starts_with('/') {
        components.clear();
      }

      for component in path.split('/') {
        match component {
          "" | "." => {}
          ".." => {
            components.pop()?;
          }
          component => components.push(component),
        }
      }

      Some(components.join("/"))
    });

    let ids = cases
      .iter()
      .map(|(name, case)| {
        project
          .insert(language, (*name).into(), Unit::new(language, &case.source))
          .0
      })
      .collect::<Vec<FileId>>();

    let sources = cases
      .iter()
      .map(|(name, case)| (*name, case.source.as_str()))
      .collect::<Vec<(&str, &str)>>();

    let mut analyzed = Vec::new();

    for (file, ((_, case), id)) in cases.iter().zip(&ids).enumerate() {
      let unit = project.get(*id).unwrap();

      let external = |reference: &Reference| {
        let (target, definition) = project.resolve(*id, reference)?;

        Some(Target {
          file: ids.iter().position(|other| *other == target)?,
          range: project.get(target)?.index.definitions[definition]
            .range
            .clone(),
        })
      };

      let diagnostics = unit.diagnostics(language, hooks, &project, *id);

      let context = Context {
        external: &external,
        file,
        sources: &sources,
      };

      let assertions =
        case.assertions(language, &unit.parse, &unit.index, &context);

      analyzed.push((assertions, diagnostics, unit.parse.clone()));
    }

    let mut definitions = HashMap::new();

    let mut duplicates = vec![Vec::new(); cases.len()];

    for (file, (assertions, _, _)) in analyzed.iter().enumerate() {
      let mut labels = assertions
        .definitions()
        .iter()
        .collect::<Vec<(&&str, &Target)>>();

      labels.sort_by_key(|(label, _)| **label);

      for (label, target) in labels {
        if definitions.insert(*label, target.clone()).is_some() {
          duplicates[file].push(Failure::Marker {
            message: format!("duplicate label `{label}`"),
          });
        }
      }
    }

    analyzed
      .into_iter()
      .zip(duplicates)
      .map(|((assertions, diagnostics, parse), duplicates)| {
        let (mut markers, unclaimed) =
          assertions.finish_with(&diagnostics, &definitions);

        markers.extend(duplicates);

        Outcome {
          diagnostics,
          markers,
          parse,
          unclaimed,
        }
      })
      .collect()
  }

  fn find_markers(
    &self,
    language: &Language,
    root: &SyntaxNode,
    lines: &[Range<usize>],
  ) -> Vec<MarkerComment<'_>> {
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

        if !after.trim().is_empty() {
          return None;
        }

        let trailing = !before.trim().is_empty();

        let marker =
          Marker::parse(&self.source[range], line, before.chars().count())?;

        if trailing && marker.as_ref().is_ok_and(|marker| marker.carets > 0) {
          return None;
        }

        Some(MarkerComment {
          line,
          marker,
          trailing,
        })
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

  fn inspection<'i>(
    &self,
    assertions: &mut Assertions<'_>,
    inspector: &'i LazyCell<
      Result<Inspector, String>,
      impl FnOnce() -> Result<Inspector, String>,
    >,
    span: Option<&Range<usize>>,
  ) -> Option<(&'i Inspector, usize, Position)> {
    let offset = span?.start;

    match &**inspector {
      Ok(inspector) => {
        Some((inspector, offset, Position::new(&self.source, offset)))
      }
      Err(message) => {
        assertions.fail(message.clone());
        None
      }
    }
  }

  fn located(
    &self,
    assertions: &mut Assertions<'_>,
    language: &Language,
    root: &SyntaxNode,
    span: Option<&Range<usize>>,
    position: &str,
  ) -> Option<(Range<usize>, Position)> {
    let Some(range) = span.and_then(|span| Self::token(language, root, span))
    else {
      assertions
        .fail(format!("marker at {position} does not point at a token"));
      return None;
    };

    let at = Position::new(&self.source, range.start);

    Some((range, at))
  }

  fn lossless(&self, parse: &Parse) -> Option<Failure> {
    let actual = parse.green.to_string();

    (actual != self.source).then(|| Failure::Lossless {
      actual,
      expected: self.source.clone(),
    })
  }

  fn markers(
    &self,
    language: &Language,
    parse: &Parse,
    diagnostics: &[Diagnostic],
  ) -> (Vec<Failure>, Vec<Diagnostic>) {
    let index = Index::new(language, parse);

    let sources = [("probe", self.source.as_str())];

    let context = Context {
      external: &|_| None,
      file: 0,
      sources: &sources,
    };

    self
      .assertions(language, parse, &index, &context)
      .finish(diagnostics)
  }

  #[must_use]
  pub fn run(&self, language: &Language) -> Vec<Failure> {
    self.run_with(language, &())
  }

  pub(crate) fn run_files(
    language: &Language,
    hooks: &impl Hooks,
    cases: &[(&str, &Self)],
  ) -> Vec<Vec<Failure>> {
    cases
      .iter()
      .zip(Self::files(language, hooks, cases))
      .map(|((_, case), outcome)| {
        case.failures(
          language,
          &outcome.parse,
          outcome.markers,
          &outcome.unclaimed,
        )
      })
      .collect()
  }

  #[must_use]
  pub fn run_with(
    &self,
    language: &Language,
    hooks: &impl Hooks,
  ) -> Vec<Failure> {
    let analysis = Analysis::with_hooks(language, &self.source, hooks);

    let (markers, unclaimed) =
      self.markers(language, &analysis.parse, &analysis.diagnostics);

    self.failures(language, &analysis.parse, markers, &unclaimed)
  }

  pub(crate) fn section(&mut self, section: Section) -> &mut Option<String> {
    match section {
      Section::Diagnostics => &mut self.diagnostics,
      Section::Format => &mut self.format,
      Section::Tree => &mut self.tree,
    }
  }

  pub(crate) fn snapshot(&self, language: &Language) -> String {
    let analysis = Analysis::new(language, &self.source);

    format!(
      "{}{}",
      language.tree(&analysis.parse),
      render(&self.source, &analysis.diagnostics),
    )
  }

  pub(crate) fn snapshot_files(
    language: &Language,
    cases: &[(&str, &Self)],
  ) -> Vec<String> {
    cases
      .iter()
      .zip(Self::files(language, &(), cases))
      .map(|((_, case), outcome)| {
        format!(
          "{}{}",
          language.tree(&outcome.parse),
          render(&case.source, &outcome.diagnostics),
        )
      })
      .collect()
  }

  fn span(&self, line: &Range<usize>, marker: &Marker) -> Option<Range<usize>> {
    if marker.carets == 0 {
      return None;
    }

    let characters = self.source[line.clone()]
      .char_indices()
      .map(|(offset, character)| {
        line.start + offset..line.start + offset + character.len_utf8()
      })
      .collect::<Vec<Range<usize>>>();

    let start = characters.get(marker.column)?.start;

    let end = characters.get(marker.column + marker.carets - 1)?.end;

    Some(start..end)
  }

  fn token(
    language: &Language,
    root: &SyntaxNode,
    span: &Range<usize>,
  ) -> Option<Range<usize>> {
    let token = root
      .token_at_offset(TextSize::try_from(span.start).ok()?)
      .right_biased()?;

    let range = Range::<usize>::from(token.text_range());

    (!language.trivia(token.kind()) && span.end <= range.end).then_some(range)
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
  fn assertions() {
    #[track_caller]
    fn case(fixture: &str, expected: &[Failure]) {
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

      assert_eq!(fixture.cases[0].run(&language), expected);
    }

    case(
      indoc! {"
        === foo
        use a;
        #   ^ error: undefined bar `a`
        use b; # error
        use c;
        # error: undefined bar `c`
      "},
      &[],
    );

    case(
      indoc! {"
        === foo
        let a;
        # <- highlight: keyword
      "},
      &[],
    );

    case(
      indoc! {"
        === foo
        # help: foo
        use a;
        #   ^ label: bar
      "},
      &[
        Failure::Diagnostics {
          actual: "2:5: error: undefined bar `a`\n".into(),
          expected: String::new(),
        },
        Failure::Marker {
          message: "help at 1:3 has no error or warning before it".into(),
        },
        Failure::Marker {
          message: "label at 3:5 has no error or warning after it".into(),
        },
      ],
    );

    case(
      indoc! {"
        === foo
        # error
        use a;
        # ^ error
        #   ^^^^^^^^^^ warning
      "},
      &[
        Failure::Diagnostics {
          actual: "2:5: error: undefined bar `a`\n".into(),
          expected: String::new(),
        },
        Failure::Marker {
          message: "marker at 1:3 has no line above it".into(),
        },
        Failure::Marker {
          message: "marker at 4:5 does not point at the line above it".into(),
        },
        Failure::Marker {
          message: "no error matches marker at 3:3".into(),
        },
      ],
    );

    case(
      indoc! {"
        === foo
        let a;
        use a;
        #^ highlight: foo
        #  ^ highlight: foo
        #   ^ hover: bar b
        #   ^ definition c
        #   ^ completion: b
        let c;
        #   ^ def c
      "},
      &[
        Failure::Marker {
          message: "expected highlight `foo` at 2:2, found `keyword`".into(),
        },
        Failure::Marker {
          message: "expected highlight `foo` at 2:4, found none".into(),
        },
        Failure::Marker {
          message: "expected hover `bar b` at 2:5, found `bar a`".into(),
        },
        Failure::Marker {
          message: "expected completions `b` at 2:5, found `a`".into(),
        },
        Failure::Marker {
          message: "expected go-to-definition at 2:5 to reach `c`".into(),
        },
      ],
    );
  }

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
        #   ^ unresolved
        let e;
        #   ^^ def
        #   ^ deff
      "},
      &[
        "expected reference at 1:5",
        "marker at 3:4 does not point at a token",
        "expected definition at 4:5",
        "duplicate label `c`",
        "expected reference at 11:5 to be unresolved",
        "marker at 15:5 does not point at a token",
        "malformed marker at 16:5: expected `def`, `ref`, `error`, `warning`, `label`, `help`, `hover`, `definition`, `completion`, `highlight` or `unresolved`, found `deff`",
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

    assert_eq!(fixture.cases[0].run_with(&language, &Warning), Vec::new());
  }
}
