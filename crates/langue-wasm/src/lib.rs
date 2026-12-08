use {
  langue_codegen::Backend,
  langue_lsp::Session,
  langue_syntax::{Language, SyntaxNode},
  rowan::WalkEvent,
  serde::Serialize,
  std::ops::Range,
  typeshare_annotation::typeshare,
  wasm_bindgen::prelude::*,
};

#[derive(Debug, PartialEq, Serialize)]
#[typeshare]
pub struct Analysis {
  pub diagnostics: Vec<Diagnostic>,
  pub highlights: Vec<Highlight>,
  pub tree: Vec<Element>,
}

#[derive(Debug, PartialEq, Serialize)]
#[typeshare]
pub struct Artifact {
  pub contents: String,
  pub path: String,
}

#[derive(Debug, PartialEq, Serialize)]
#[typeshare]
pub struct Diagnostic {
  pub from: u32,
  pub message: String,
  pub severity: Severity,
  pub to: u32,
}

#[derive(Debug, PartialEq, Serialize)]
#[typeshare]
pub struct Document {
  pub diagnostics: Vec<Diagnostic>,
  pub highlights: Vec<Highlight>,
}

#[derive(Debug, PartialEq, Serialize)]
#[typeshare]
pub struct Element {
  pub from: u32,
  pub kind: String,
  pub parent: Option<u32>,
  pub to: u32,
  pub token: bool,
}

#[derive(Debug, PartialEq, Serialize)]
#[typeshare]
pub struct Generated {
  pub artifacts: Vec<Artifact>,
  pub diagnostics: Vec<Diagnostic>,
}

#[derive(Debug, PartialEq, Serialize)]
#[typeshare]
pub struct Highlight {
  pub from: u32,
  pub name: String,
  pub to: u32,
}

#[wasm_bindgen]
pub struct LanguageServer {
  session: Session,
}

#[wasm_bindgen]
#[derive(Debug, Default)]
pub struct Playground {
  language: Option<Language>,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
#[typeshare]
pub enum Severity {
  Error,
  Warning,
}

struct Offsets(Vec<u32>);

impl Diagnostic {
  fn new(diagnostic: langue_syntax::Diagnostic, offsets: &Offsets) -> Self {
    Self {
      from: offsets.get(diagnostic.range.start),
      message: diagnostic.message,
      severity: match diagnostic.severity {
        langue_syntax::Severity::Error => Severity::Error,
        langue_syntax::Severity::Warning => Severity::Warning,
      },
      to: offsets.get(diagnostic.range.end),
    }
  }
}

impl Element {
  fn tree(
    language: &Language,
    root: &SyntaxNode,
    offsets: &Offsets,
  ) -> Vec<Self> {
    let mut elements = Vec::new();

    let mut parents = Vec::new();

    for event in root.preorder_with_tokens() {
      match event {
        WalkEvent::Enter(element) => {
          let (from, to) = offsets.range(element.text_range().into());

          let index = u32::try_from(elements.len()).unwrap_or(u32::MAX);

          elements.push(Self {
            from,
            kind: language.name(element.kind()).into(),
            parent: parents.last().copied(),
            to,
            token: element.as_token().is_some(),
          });

          if element.as_node().is_some() {
            parents.push(index);
          }
        }
        WalkEvent::Leave(element) => {
          if element.as_node().is_some() {
            parents.pop();
          }
        }
      }
    }

    elements
  }
}

impl LanguageServer {
  #[must_use]
  pub fn published(&self, uri: &str) -> Document {
    let diagnostics =
      self
        .session
        .diagnostics(uri)
        .map_or_default(|(text, diagnostics)| {
          let offsets = Offsets::new(&text);

          diagnostics
            .into_iter()
            .map(|diagnostic| Diagnostic::new(diagnostic, &offsets))
            .collect()
        });

    let highlights =
      self
        .session
        .highlights(uri)
        .map_or_default(|(text, highlights)| {
          let offsets = Offsets::new(&text);

          highlights
            .into_iter()
            .map(|highlight| Highlight::new(highlight, &offsets))
            .collect()
        });

    Document {
      diagnostics,
      highlights,
    }
  }
}

impl Highlight {
  fn new(highlight: langue_syntax::Highlight, offsets: &Offsets) -> Self {
    let (from, to) = offsets.range(highlight.range);

    Self {
      from,
      name: highlight.name,
      to,
    }
  }
}

#[wasm_bindgen]
impl LanguageServer {
  /// # Errors
  ///
  /// Returns a `JsError` if serialization fails.
  pub fn document(&self, uri: &str) -> Result<JsValue, JsError> {
    serialize(&self.published(uri))
  }

  #[must_use]
  pub fn handle(&mut self, message: &str) -> Vec<String> {
    self.session.handle(message)
  }

  #[wasm_bindgen(constructor)]
  pub fn new(grammar: &str) -> Result<LanguageServer, JsError> {
    let Ok(language) = grammar.parse::<Language>() else {
      return Err(JsError::new("invalid grammar"));
    };

    Ok(Self {
      session: Session::new(language, ()),
    })
  }
}

impl Offsets {
  fn get(&self, byte: usize) -> u32 {
    self.0[byte]
  }

  fn new(text: &str) -> Self {
    let mut offsets = vec![0; text.len() + 1];

    let mut units = 0;

    for (index, character) in text.char_indices() {
      offsets[index] = units;
      units += u32::try_from(character.len_utf16()).unwrap_or(u32::MAX);
    }

    offsets[text.len()] = units;

    Self(offsets)
  }

  fn range(&self, range: Range<usize>) -> (u32, u32) {
    (self.get(range.start), self.get(range.end))
  }
}

impl Playground {
  #[must_use]
  pub fn analysis(&self, text: &str) -> Option<Analysis> {
    let language = self.language.as_ref()?;

    let offsets = Offsets::new(text);

    let analysis = langue_semantics::Analysis::new(language, text);

    Some(Analysis {
      diagnostics: analysis
        .diagnostics
        .into_iter()
        .map(|diagnostic| Diagnostic::new(diagnostic, &offsets))
        .collect(),
      highlights: analysis
        .highlights
        .into_iter()
        .map(|highlight| Highlight::new(highlight, &offsets))
        .collect(),
      tree: Element::tree(language, &analysis.parse.syntax(), &offsets),
    })
  }

  pub fn diagnostics(&mut self, grammar: &str) -> Vec<Diagnostic> {
    let offsets = Offsets::new(grammar);

    let (diagnostics, language) = langue_syntax::check_and_compile(grammar);

    if language.is_some() {
      self.language = language;
    }

    diagnostics
      .into_iter()
      .map(|diagnostic| Diagnostic::new(diagnostic, &offsets))
      .collect()
  }

  #[must_use]
  pub fn generated(grammar: &str, backend: &str) -> Generated {
    let offsets = Offsets::new(grammar);

    let Ok(backend) = backend.parse::<Backend>() else {
      return Generated {
        artifacts: Vec::new(),
        diagnostics: vec![Diagnostic {
          from: 0,
          message: format!("unknown backend `{backend}`"),
          severity: Severity::Error,
          to: 0,
        }],
      };
    };

    match backend.generate(grammar, None) {
      Ok(artifacts) => Generated {
        artifacts: artifacts
          .into_iter()
          .map(|artifact| Artifact {
            contents: artifact.contents,
            path: artifact.path.display().to_string(),
          })
          .collect(),
        diagnostics: Vec::new(),
      },
      Err(diagnostics) => Generated {
        artifacts: Vec::new(),
        diagnostics: diagnostics
          .into_iter()
          .map(|diagnostic| Diagnostic::new(diagnostic, &offsets))
          .collect(),
      },
    }
  }
}

#[wasm_bindgen]
impl Playground {
  /// # Errors
  ///
  /// Returns a `JsError` if serialization fails.
  pub fn analyze(&self, text: &str) -> Result<JsValue, JsError> {
    serialize(&self.analysis(text))
  }

  /// # Errors
  ///
  /// Returns a `JsError` if serialization fails.
  pub fn compile(&mut self, grammar: &str) -> Result<JsValue, JsError> {
    serialize(&self.diagnostics(grammar))
  }

  #[must_use]
  pub fn format(&self, text: &str) -> Option<String> {
    langue_fmt::format(self.language.as_ref()?, text).ok()
  }

  /// # Errors
  ///
  /// Returns a `JsError` if serialization fails.
  pub fn generate(grammar: &str, backend: &str) -> Result<JsValue, JsError> {
    serialize(&Self::generated(grammar, backend))
  }

  #[must_use]
  #[wasm_bindgen(constructor)]
  pub fn new() -> Self {
    Self::default()
  }
}

fn serialize(value: &impl Serialize) -> Result<JsValue, JsError> {
  serde_wasm_bindgen::to_value(value)
    .map_err(|error| JsError::new(&error.to_string()))
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn analysis() {
    let mut playground = Playground::new();

    assert_eq!(
      playground.diagnostics(
        r"grammar foo; token bar = /\S+/ @highlight(baz); trivia space = /\s+/; Qux = bar*;"
      ),
      Vec::new(),
    );

    assert_eq!(
      playground.analysis("é a"),
      Some(Analysis {
        diagnostics: Vec::new(),
        highlights: vec![
          Highlight {
            from: 0,
            name: "baz".into(),
            to: 1,
          },
          Highlight {
            from: 2,
            name: "baz".into(),
            to: 3,
          },
        ],
        tree: vec![
          node("ROOT", 0, 3, None),
          node("Qux", 0, 3, Some(0)),
          token("bar", 0, 1, 1),
          token("space", 1, 2, 1),
          token("bar", 2, 3, 1),
        ],
      }),
    );
  }

  #[test]
  fn diagnostics() {
    let mut playground = Playground::new();

    assert_eq!(
      playground.diagnostics("grammar foo; Bar = baz;"),
      vec![Diagnostic {
        from: 19,
        message: "undefined rule or token `baz`".into(),
        severity: Severity::Error,
        to: 22,
      }],
    );

    assert_eq!(playground.analysis("baz"), None);

    playground.diagnostics("grammar foo; Bar = 'baz';");

    playground.diagnostics("grammar foo; Bar = baz;");

    assert_eq!(playground.analysis("baz").unwrap().diagnostics, Vec::new());
  }

  #[test]
  fn published() {
    let Ok(mut server) = LanguageServer::new(
      "grammar foo; kind bar: hoisted; token name = /[a-z]+/; trivia space = /\\s+/; Items = Use*; Use = 'use' name @ref(bar);",
    ) else {
      panic!("invalid grammar");
    };

    for message in [
      r#"{"id":0,"method":"initialize","params":{"capabilities":{}}}"#,
      r#"{"method":"initialized","params":{}}"#,
      r#"{"method":"textDocument/didOpen","params":{"textDocument":{"languageId":"foo","text":"use a","uri":"file:///foo","version":1}}}"#,
    ] {
      let _ = server.handle(message);
    }

    assert_eq!(
      server.published("file:///bar"),
      Document {
        diagnostics: Vec::new(),
        highlights: Vec::new(),
      },
    );

    assert_eq!(
      server.published("file:///foo"),
      Document {
        diagnostics: vec![Diagnostic {
          from: 4,
          message: "undefined bar `a`".into(),
          severity: Severity::Error,
          to: 5,
        }],
        highlights: vec![Highlight {
          from: 0,
          name: "keyword".into(),
          to: 3,
        }],
      },
    );
  }

  #[test]
  fn language_server() {
    let Ok(mut server) = LanguageServer::new("grammar foo;") else {
      panic!("invalid grammar");
    };

    assert_eq!(
      server.handle(r#"{"id":0,"method":"shutdown"}"#),
      vec![
        r#"{"id":0,"error":{"code":-32002,"message":"Server not initialized"},"jsonrpc":"2.0"}"#,
      ],
    );
  }

  #[test]
  fn format() {
    let mut playground = Playground::new();

    playground.diagnostics(
      r"grammar foo; token bar = /[a-z]+/; trivia space = /\s+/; Baz = bar*;",
    );

    assert_eq!(playground.format("a   b"), Some("a b".into()));
  }

  #[test]
  fn generated() {
    #[track_caller]
    fn case(backend: &str, expected: &Generated) {
      assert_eq!(
        &Playground::generated("grammar foo; Bar = 'baz';", backend),
        expected,
      );
    }

    case(
      "foo",
      &Generated {
        artifacts: Vec::new(),
        diagnostics: vec![Diagnostic {
          from: 0,
          message: "unknown backend `foo`".into(),
          severity: Severity::Error,
          to: 0,
        }],
      },
    );

    case(
      "lark",
      &Generated {
        artifacts: vec![Artifact {
          contents: "start: r_bar\nr_bar: \"baz\"\n".into(),
          path: "grammar.lark".into(),
        }],
        diagnostics: Vec::new(),
      },
    );
  }

  fn node(kind: &str, from: u32, to: u32, parent: Option<u32>) -> Element {
    Element {
      from,
      kind: kind.into(),
      parent,
      to,
      token: false,
    }
  }

  fn token(kind: &str, from: u32, to: u32, parent: u32) -> Element {
    Element {
      from,
      kind: kind.into(),
      parent: Some(parent),
      to,
      token: true,
    }
  }
}
