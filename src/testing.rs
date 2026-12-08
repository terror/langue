use {super::*, pretty_assertions::assert_eq};

pub(crate) struct AnalyzerTest {
  expected: Vec<Diagnostic>,
  text: String,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Caret {
  pub(crate) note: String,
  pub(crate) range: Range<usize>,
}

impl AnalyzerTest {
  fn draw(text: &str, diagnostics: &[Diagnostic]) -> String {
    let mut notes = Vec::new();

    for diagnostic in diagnostics {
      for label in &diagnostic.labels {
        notes.push((label.range.clone(), format!("label: {}", label.message)));
      }

      let severity = match diagnostic.severity {
        Severity::Error => "error",
        Severity::Warning => "warning",
      };

      notes.push((
        diagnostic.range.clone(),
        format!("{severity}: {}", diagnostic.message),
      ));
    }

    let mut drawn = String::new();
    let mut start = 0;

    for line in text.split_inclusive('\n') {
      let content = line.trim_end_matches('\n');
      let end = start + content.len();

      drawn.push_str(content);
      drawn.push('\n');

      for (range, note) in &notes {
        if range.is_empty() || range.start < start || range.end > end {
          continue;
        }

        drawn.push_str(&" ".repeat(range.start - start));
        drawn.push_str(&"^".repeat(range.len()));
        drawn.push(' ');
        drawn.push_str(note);
        drawn.push('\n');
      }

      start += line.len();
    }

    drawn
  }

  pub(crate) fn error(self, message: &str, range: Range<usize>) -> Self {
    self.expect(message, range, Severity::Error)
  }

  fn expect(
    mut self,
    message: &str,
    range: Range<usize>,
    severity: Severity,
  ) -> Self {
    self.expected.push(Diagnostic {
      severity,
      ..Diagnostic::new(message, range)
    });

    self
  }

  pub(crate) fn help(mut self, help: &str) -> Self {
    let diagnostic = self.expected.pop().unwrap().help(help);
    self.expected.push(diagnostic);
    self
  }

  pub(crate) fn label(mut self, message: &str, range: Range<usize>) -> Self {
    let diagnostic = self.expected.pop().unwrap().label(message, range);
    self.expected.push(diagnostic);
    self
  }

  pub(crate) fn new(text: &str) -> Self {
    let (text, carets) = carets(text);

    let mut expected = Vec::new();
    let mut labels = Vec::new();

    for Caret { note, range } in carets {
      let Some((kind, message)) = note.split_once(": ") else {
        panic!("caret note `{note}` has no kind");
      };

      let severity = match kind {
        "error" => Severity::Error,
        "label" => {
          labels.push(Label {
            message: message.into(),
            range,
          });
          continue;
        }
        "warning" => Severity::Warning,
        _ => panic!("unknown caret note kind `{kind}`"),
      };

      expected.push(Diagnostic {
        labels: mem::take(&mut labels),
        severity,
        ..Diagnostic::new(message, range)
      });
    }

    assert!(
      labels.is_empty(),
      "label caret without a following diagnostic"
    );

    Self { expected, text }
  }

  #[track_caller]
  pub(crate) fn run(mut self) {
    let actual =
      Analyzer::analyze(&Context::new(&Parser::parse(&self.text).unwrap()))
        .into_iter()
        .map(|diagnostic| Diagnostic {
          code: None,
          ..diagnostic
        })
        .collect::<Vec<Diagnostic>>();

    self.expected.sort_by(|a, b| {
      a.range
        .start
        .cmp(&b.range.start)
        .then_with(|| a.message.cmp(&b.message))
    });

    assert_eq!(
      actual,
      self.expected,
      "actual diagnostics:\n{}",
      Self::draw(&self.text, &actual),
    );
  }

  pub(crate) fn warning(self, message: &str, range: Range<usize>) -> Self {
    self.expect(message, range, Severity::Warning)
  }
}

#[track_caller]
pub(crate) fn assert_tree(grammar: &str, text: &str, expected: &str) {
  let language = grammar.parse::<Language>().unwrap();
  assert_eq!(language.tree(&language.parse(text)).to_string(), expected);
}

pub(crate) fn carets(text: &str) -> (String, Vec<Caret>) {
  let mut stripped = String::new();
  let mut carets = Vec::new();
  let mut target = 0..0;

  for line in text.split_inclusive('\n') {
    let trimmed = line.trim_start();

    if !trimmed.starts_with('^') {
      target =
        stripped.len()..stripped.len() + line.trim_end_matches('\n').len();
      stripped.push_str(line);
      continue;
    }

    let column = line.len() - trimmed.len();
    let width = trimmed.len() - trimmed.trim_start_matches('^').len();
    let start = target.start + column;

    assert!(
      start + width <= target.end,
      "caret past the end of its line: {line:?}",
    );

    carets.push(Caret {
      note: trimmed[width..].trim().into(),
      range: start..start + width,
    });
  }

  (stripped, carets)
}

#[cfg(test)]
mod tests {
  use {super::*, indoc::indoc, pretty_assertions::assert_eq};

  #[test]
  fn carets() {
    #[track_caller]
    fn case(text: &str, stripped: &str, expected: &[(&str, Range<usize>)]) {
      assert_eq!(
        super::carets(text),
        (
          stripped.into(),
          expected
            .iter()
            .map(|(note, range)| Caret {
              note: (*note).into(),
              range: range.clone(),
            })
            .collect(),
        ),
      );
    }

    case("foo bar\n", "foo bar\n", &[]);

    case(
      indoc! {"
        foo bar
        ^^^ baz
            ^^^ qux
        bar foo
          ^ quux
      "},
      "foo bar\nbar foo\n",
      &[("baz", 0..3), ("qux", 4..7), ("quux", 10..11)],
    );
  }

  #[test]
  fn draw() {
    assert_eq!(
      AnalyzerTest::draw(
        "foo bar\nbaz\n",
        &[
          Diagnostic::warning("qux", 4..7).label("quux", 0..3),
          Diagnostic::new("corge", 3..9),
          Diagnostic::new("grault", 8..11),
        ],
      ),
      indoc! {"
        foo bar
        ^^^ label: quux
            ^^^ warning: qux
        baz
        ^^^ error: grault
      "},
    );
  }
}
