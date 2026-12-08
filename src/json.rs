use super::*;

#[derive(Serialize, JsonSchema)]
struct Changed {
  change: String,
  kind: String,
  #[serde(skip_serializing_if = "Option::is_none")]
  new: Option<Excerpt>,
  #[serde(skip_serializing_if = "Option::is_none")]
  old: Option<Excerpt>,
  #[serde(skip_serializing_if = "Option::is_none")]
  references: Option<usize>,
}

#[derive(Serialize, JsonSchema)]
pub struct Changes {
  changes: Vec<Changed>,
}

impl Changes {
  #[must_use]
  pub fn new(
    language: &Language,
    old: &str,
    new: &str,
    changes: &[Change],
  ) -> Self {
    Self {
      changes: changes
        .iter()
        .map(|change| Changed {
          change: match change {
            Change::Delete { .. } => "delete",
            Change::Insert { .. } => "insert",
            Change::Rename { .. } => "rename",
            Change::Update { .. } => "update",
          }
          .into(),
          kind: language.name(change.kind()).to_owned(),
          new: change.new_range().map(|range| Excerpt::new(new, &range)),
          old: change.old_range().map(|range| Excerpt::new(old, &range)),
          references: match change {
            Change::Rename { references, .. } => Some(*references),
            _ => None,
          },
        })
        .collect(),
    }
  }
}

#[derive(Serialize, JsonSchema)]
pub struct Coverage {
  covered: usize,
  total: usize,
  uncovered: Vec<Uncovered>,
}

impl Coverage {
  #[must_use]
  pub fn new(
    source: &str,
    coverage: &crate::Coverage,
    uncovered: &[&Point],
  ) -> Self {
    Self {
      covered: coverage.covered(),
      total: coverage.total(),
      uncovered: uncovered
        .iter()
        .map(|point| Uncovered {
          kind: point.kind.to_string(),
          range: Region::new(source, &point.range),
          rule: point.rule.clone(),
          text: point.text(source),
        })
        .collect(),
    }
  }
}

#[derive(Serialize, JsonSchema)]
pub struct Decoding {
  allowed: Vec<String>,
  complete: bool,
  expected: Vec<String>,
  prefix: usize,
  viable: bool,
}

impl Decoding {
  #[must_use]
  pub fn new(
    language: &Language,
    text: &str,
    tokens: &[String],
  ) -> Option<Self> {
    let vocabulary = Vocabulary::new(tokens);

    let mut decoder = Decoder::new(language, &vocabulary)?;

    let prefix = if decoder.push(text.as_bytes()) {
      text.len()
    } else {
      text
        .char_indices()
        .find(|(_, character)| {
          !decoder.push(character.encode_utf8(&mut [0; 4]).as_bytes())
        })
        .map_or(text.len(), |(index, _)| index)
    };

    Some(Self {
      allowed: tokens
        .iter()
        .zip(decoder.mask())
        .filter(|(_, allowed)| *allowed)
        .map(|(token, _)| token.clone())
        .collect(),
      complete: decoder.complete(),
      expected: decoder
        .expected()
        .into_iter()
        .map(|kind| language.name(kind).to_owned())
        .collect(),
      prefix,
      viable: prefix == text.len(),
    })
  }
}

#[derive(Serialize, JsonSchema)]
pub struct Diagnostics {
  diagnostics: Vec<Problem>,
  #[serde(skip_serializing_if = "Option::is_none")]
  messages: Option<Vec<Problem>>,
}

impl Diagnostics {
  #[must_use]
  pub fn files(
    files: &[(&Path, &str, Vec<Diagnostic>)],
    sources: &[(FileId, &Path, &str)],
  ) -> Self {
    Self {
      diagnostics: files
        .iter()
        .flat_map(|(path, text, diagnostics)| {
          diagnostics.iter().map(|diagnostic| Problem {
            path: Some(path.display().to_string()),
            ..Problem::new(text, diagnostic, sources)
          })
        })
        .collect(),
      messages: None,
    }
  }

  #[must_use]
  pub fn messages(self, text: &str, diagnostics: &[Diagnostic]) -> Self {
    Self {
      messages: Some(Problem::all(text, diagnostics)),
      ..self
    }
  }

  #[must_use]
  pub fn new(text: &str, diagnostics: &[Diagnostic]) -> Self {
    Self {
      diagnostics: Problem::all(text, diagnostics),
      messages: None,
    }
  }
}

#[derive(Serialize, JsonSchema)]
struct Edit {
  range: Region,
  text: String,
}

#[derive(Serialize, JsonSchema)]
struct Excerpt {
  range: Region,
  text: String,
}

impl Excerpt {
  fn new(text: &str, range: &Range<usize>) -> Self {
    Self {
      range: Region::new(text, range),
      text: text[range.clone()].to_owned(),
    }
  }
}

#[derive(Serialize, JsonSchema)]
struct Fix {
  edits: Vec<Edit>,
  title: String,
}

#[derive(Serialize, JsonSchema)]
pub struct Formatted {
  diagnostics: Vec<Problem>,
  formatted: Option<String>,
}

impl Formatted {
  #[must_use]
  pub fn new(text: &str, result: &Result<String, Vec<Diagnostic>>) -> Self {
    match result {
      Ok(formatted) => Self {
        diagnostics: Vec::new(),
        formatted: Some(formatted.clone()),
      },
      Err(diagnostics) => Self {
        diagnostics: Problem::all(text, diagnostics),
        formatted: None,
      },
    }
  }
}

#[derive(Serialize, JsonSchema)]
struct Found {
  bindings: BTreeMap<String, Excerpt>,
  #[serde(skip_serializing_if = "Option::is_none")]
  path: Option<String>,
  range: Region,
  text: String,
}

#[derive(Serialize, JsonSchema)]
struct Label {
  message: String,
  #[serde(skip_serializing_if = "Option::is_none")]
  path: Option<String>,
  range: Region,
}

#[derive(Serialize, JsonSchema)]
struct Location {
  column: usize,
  line: usize,
  offset: usize,
}

impl Location {
  fn new(text: &str, offset: usize) -> Self {
    let position = Position::new(text, offset);

    Self {
      column: position.column(),
      line: position.line(),
      offset,
    }
  }
}

#[derive(Default, Serialize, JsonSchema)]
pub struct Matches {
  matches: Vec<Found>,
}

impl Matches {
  #[must_use]
  pub fn is_empty(&self) -> bool {
    self.matches.is_empty()
  }

  pub fn push(&mut self, path: Option<&str>, text: &str, found: &Match) {
    self.matches.push(Found {
      bindings: found
        .bindings
        .iter()
        .map(|(name, range)| (name.clone(), Excerpt::new(text, range)))
        .collect(),
      path: path.map(str::to_owned),
      range: Region::new(text, &found.range),
      text: text[found.range.clone()].to_owned(),
    });
  }
}

#[derive(Serialize, JsonSchema)]
pub struct Merged {
  conflicts: usize,
  text: String,
}

impl From<Merge> for Merged {
  fn from(merge: Merge) -> Self {
    Self {
      conflicts: merge.conflicts,
      text: merge.text,
    }
  }
}

#[derive(Serialize, JsonSchema)]
struct Node {
  #[serde(skip_serializing_if = "Option::is_none")]
  children: Option<Vec<Node>>,
  kind: String,
  range: Span,
  #[serde(skip_serializing_if = "Option::is_none")]
  text: Option<String>,
}

impl Node {
  fn new(language: &Language, element: SyntaxElement) -> Self {
    let kind = language.name(element.kind()).to_string();

    let range = Range::<usize>::from(element.text_range()).into();

    match element {
      SyntaxElement::Node(node) => Self {
        children: Some(
          node
            .children_with_tokens()
            .map(|child| Self::new(language, child))
            .collect(),
        ),
        kind,
        range,
        text: None,
      },
      SyntaxElement::Token(token) => Self {
        children: None,
        kind,
        range,
        text: Some(token.text().to_string()),
      },
    }
  }
}

#[derive(Serialize, JsonSchema)]
struct Problem {
  code: Option<&'static str>,
  fixes: Vec<Fix>,
  help: Option<String>,
  labels: Vec<Label>,
  message: String,
  #[serde(skip_serializing_if = "Option::is_none")]
  path: Option<String>,
  range: Region,
  severity: &'static str,
}

impl Problem {
  fn all(text: &str, diagnostics: &[Diagnostic]) -> Vec<Self> {
    diagnostics
      .iter()
      .map(|diagnostic| Self::new(text, diagnostic, &[]))
      .collect()
  }

  fn new(
    text: &str,
    diagnostic: &Diagnostic,
    sources: &[(FileId, &Path, &str)],
  ) -> Self {
    let fixes = diagnostic
      .fixes
      .iter()
      .map(|fix| Fix {
        edits: fix
          .edits
          .iter()
          .map(|edit| Edit {
            range: Region::new(text, &edit.range),
            text: edit.text.clone(),
          })
          .collect(),
        title: fix.title.clone(),
      })
      .collect();

    let labels = diagnostic
      .labels
      .iter()
      .filter_map(|label| {
        let (path, text) = match label.file {
          Some(file) => {
            let (_, path, text) =
              sources.iter().find(|(other, _, _)| *other == file)?;

            (Some(path.display().to_string()), *text)
          }
          None => (None, text),
        };

        Some(Label {
          message: label.message.clone(),
          path,
          range: Region::new(text, &label.range),
        })
      })
      .collect();

    Self {
      code: diagnostic.code,
      fixes,
      help: diagnostic.help.clone(),
      labels,
      message: diagnostic.message.clone(),
      path: None,
      range: Region::new(text, &diagnostic.range),
      severity: diagnostic.severity.into(),
    }
  }
}

#[derive(Serialize, JsonSchema)]
struct Region {
  end: Location,
  start: Location,
}

impl Region {
  fn new(text: &str, range: &Range<usize>) -> Self {
    Self {
      end: Location::new(text, range.end),
      start: Location::new(text, range.start),
    }
  }
}

#[derive(Serialize, JsonSchema)]
pub(crate) struct Span {
  end: usize,
  start: usize,
}

impl From<Range<usize>> for Span {
  fn from(range: Range<usize>) -> Self {
    Self {
      end: range.end,
      start: range.start,
    }
  }
}

#[derive(Serialize, JsonSchema)]
pub struct SyntaxTree {
  diagnostics: Vec<Problem>,
  tree: Node,
}

impl SyntaxTree {
  #[must_use]
  pub fn new(language: &Language, text: &str, parse: &Parse) -> Self {
    Self {
      diagnostics: Problem::all(
        text,
        &language.repair(text, parse, &parse.errors),
      ),
      tree: Node::new(language, parse.syntax().into()),
    }
  }
}

#[derive(Serialize, JsonSchema)]
struct TestFailure {
  actual: Option<String>,
  case: String,
  diagnostics: Option<String>,
  expected: Option<String>,
  kind: &'static str,
  message: String,
  path: String,
}

#[derive(Serialize, JsonSchema)]
pub struct TestReport {
  cases: usize,
  coverage: Option<Coverage>,
  failed: usize,
  failures: Vec<TestFailure>,
}

impl TestReport {
  #[must_use]
  pub fn new(
    results: &[(&Path, String, Vec<Failure>)],
    coverage: Option<Coverage>,
  ) -> Self {
    let failures = results
      .iter()
      .flat_map(|(path, case, failures)| {
        failures.iter().map(move |failure| TestFailure {
          actual: failure.comparison().map(|(_, actual)| actual.to_owned()),
          case: case.clone(),
          diagnostics: match failure {
            Failure::Unformattable { diagnostics } => Some(diagnostics.clone()),
            _ => None,
          },
          expected: failure
            .comparison()
            .map(|(expected, _)| expected.to_owned()),
          kind: failure.kind(),
          message: failure.summary().to_owned(),
          path: path.display().to_string(),
        })
      })
      .collect();

    Self {
      cases: results.len(),
      coverage,
      failed: results
        .iter()
        .filter(|(_, _, failures)| !failures.is_empty())
        .count(),
      failures,
    }
  }
}

#[derive(Serialize, JsonSchema)]
struct Uncovered {
  kind: String,
  range: Region,
  rule: String,
  text: String,
}
