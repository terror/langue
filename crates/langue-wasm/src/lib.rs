use {
  langue_codegen::Backend,
  langue_lsp::Session,
  langue_syntax::{Bundle, Language, SyntaxNode},
  rowan::WalkEvent,
  serde::{Deserialize, Serialize},
  std::{
    ops::Range,
    path::{Path, PathBuf},
  },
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

#[derive(Debug, Deserialize)]
#[typeshare]
pub struct Source {
  pub name: String,
  pub text: String,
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

  fn with_sources(sources: &[Source]) -> Result<Self, JsError> {
    let Some((_, Some(language))) =
      bundle(sources).map(|bundle| compile(&bundle))
    else {
      return Err(JsError::new("invalid grammar"));
    };

    Ok(Self {
      session: Session::new(language, ()),
    })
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
  pub fn new(sources: JsValue) -> Result<LanguageServer, JsError> {
    Self::with_sources(&deserialize(sources)?)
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

  pub fn diagnostics(&mut self, sources: &[Source]) -> Vec<Vec<Diagnostic>> {
    let Some(bundle) = bundle(sources) else {
      return Vec::new();
    };

    let (diagnostics, language) = compile(&bundle);

    if language.is_some() {
      self.language = language;
    }

    let files = bundle.files(diagnostics);

    sources
      .iter()
      .map(|source| {
        let Some((_, text, diagnostics)) = files
          .iter()
          .find(|(path, _, _)| *path == Path::new(&source.name))
        else {
          return Vec::new();
        };

        let offsets = Offsets::new(text);

        diagnostics
          .iter()
          .cloned()
          .map(|diagnostic| Diagnostic::new(diagnostic, &offsets))
          .collect()
      })
      .collect()
  }

  #[must_use]
  pub fn generated(sources: &[Source], backend: &str) -> Generated {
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

    let Some(bundle) = bundle(sources) else {
      return Generated {
        artifacts: Vec::new(),
        diagnostics: Vec::new(),
      };
    };

    let generated = if bundle.diagnostics().is_empty() {
      backend.generate(bundle.text(), None)
    } else {
      Err(bundle.diagnostics().to_vec())
    };

    let offsets = Offsets::new(&sources[0].text);

    match generated {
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
        diagnostics: bundle
          .root(diagnostics)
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
  pub fn compile(&mut self, sources: JsValue) -> Result<JsValue, JsError> {
    serialize(&self.diagnostics(&deserialize(sources)?))
  }

  #[must_use]
  pub fn format(&self, text: &str) -> Option<String> {
    langue_fmt::format(self.language.as_ref()?, text).ok()
  }

  /// # Errors
  ///
  /// Returns a `JsError` if serialization fails.
  pub fn generate(sources: JsValue, backend: &str) -> Result<JsValue, JsError> {
    serialize(&Self::generated(&deserialize(sources)?, backend))
  }

  #[must_use]
  #[wasm_bindgen(constructor)]
  pub fn new() -> Self {
    Self::default()
  }
}

fn bundle(sources: &[Source]) -> Option<Bundle> {
  let root = sources.first()?;

  Some(Bundle::memory(
    Path::new(&root.name),
    sources
      .iter()
      .map(|source| (PathBuf::from(&source.name), source.text.clone()))
      .collect(),
  ))
}

fn compile(
  bundle: &Bundle,
) -> (Vec<langue_syntax::Diagnostic>, Option<Language>) {
  if !bundle.diagnostics().is_empty() {
    return (bundle.diagnostics().to_vec(), None);
  }

  let (diagnostics, language) = langue_syntax::check_and_compile(bundle.text());

  let (languages, unresolved) = bundle.languages();

  let language = language.map(|mut language| {
    for (name, embedded) in languages {
      language.embed(name, embedded);
    }

    language
  });

  (
    diagnostics.into_iter().chain(unresolved).collect(),
    language,
  )
}

fn deserialize(sources: JsValue) -> Result<Vec<Source>, JsError> {
  serde_wasm_bindgen::from_value(sources)
    .map_err(|error| JsError::new(&error.to_string()))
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
      playground.diagnostics(&sources(&[(
        "foo.langue",
        r"grammar foo; token bar = /\S+/ @highlight(baz); trivia space = /\s+/; Qux = bar*;"
      )])),
      [Vec::new()],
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
      playground.diagnostics(&sources(&[
        (
          "foo.langue",
          "grammar foo; import 'bar.langue'; Foo = baz Bar;"
        ),
        ("bar.langue", "Bar = qux;"),
        ("baz.langue", "Bar = qux;"),
      ])),
      [
        vec![Diagnostic {
          from: 40,
          message: "undefined rule or token `baz`".into(),
          severity: Severity::Error,
          to: 43,
        }],
        vec![Diagnostic {
          from: 6,
          message: "undefined rule or token `qux`".into(),
          severity: Severity::Error,
          to: 9,
        }],
        Vec::new(),
      ],
    );

    assert_eq!(playground.analysis("baz"), None);

    playground.diagnostics(&sources(&[("foo", "grammar foo; Bar = 'baz';")]));

    playground.diagnostics(&sources(&[("foo", "grammar foo; Bar = baz;")]));

    assert_eq!(playground.analysis("baz").unwrap().diagnostics, Vec::new());
  }

  #[test]
  fn published() {
    let Ok(mut server) = LanguageServer::with_sources(&sources(&[
      (
        "foo.langue",
        "grammar foo; import 'bar.langue'; Items = Use*; Use = 'use' name @ref(bar);",
      ),
      (
        "bar.langue",
        "kind bar: hoisted; token name = /[a-z]+/; trivia space = /\\s+/;",
      ),
    ])) else {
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
    let Ok(mut server) =
      LanguageServer::with_sources(&sources(&[("foo", "grammar foo;")]))
    else {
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

    playground.diagnostics(&sources(&[(
      "foo",
      r"grammar foo; token bar = /[a-z]+/; trivia space = /\s+/; Baz = bar*;",
    )]));

    assert_eq!(playground.format("a   b"), Some("a b".into()));
  }

  #[test]
  fn generated() {
    #[track_caller]
    fn case(backend: &str, expected: &Generated) {
      assert_eq!(
        &Playground::generated(
          &sources(&[("foo.langue", "grammar foo; Bar = 'baz';")]),
          backend,
        ),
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

  #[test]
  fn generated_import() {
    assert_eq!(
      Playground::generated(
        &sources(&[("foo.langue", "grammar foo; import 'bar.langue';")]),
        "lark",
      ),
      Generated {
        artifacts: Vec::new(),
        diagnostics: vec![Diagnostic {
          from: 20,
          message: "failed to read import 'bar.langue': file not found".into(),
          severity: Severity::Error,
          to: 32,
        }],
      },
    );
  }

  #[test]
  fn languages() {
    let mut playground = Playground::new();

    assert_eq!(
      playground.diagnostics(&sources(&[
        ("foo.langue", "grammar foo; language bar = 'bar.langue'; language baz = 'baz.langue'; Foo = 'foo';"),
        ("bar.langue", "grammar bar; Bar = 'bar';"),
      ])),
      [
        vec![Diagnostic {
          from: 57,
          message: "failed to load language `baz` from 'baz.langue': file not found".into(),
          severity: Severity::Warning,
          to: 69,
        }],
        Vec::new(),
      ],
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

  fn sources(sources: &[(&str, &str)]) -> Vec<Source> {
    sources
      .iter()
      .map(|(name, text)| Source {
        name: (*name).into(),
        text: (*text).into(),
      })
      .collect()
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
