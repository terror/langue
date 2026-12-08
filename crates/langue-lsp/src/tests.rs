use {
  super::*,
  langue_semantics::Checker,
  pretty_assertions::assert_eq,
  serde_json::{Value, json},
};

struct Step {
  effect: Option<Box<dyn FnOnce()>>,
  expected: Vec<Value>,
  message: lsp_server::Message,
}

struct Test {
  capabilities: lsp_types::ServerCapabilities,
  client: Receiver<Outgoing>,
  server: Server,
  steps: Vec<Step>,
}

impl Test {
  fn change(self, version: i32, range: lsp_types::Range, text: &str) -> Self {
    self.notification::<notification::DidChangeTextDocument>(
      lsp_types::DidChangeTextDocumentParams {
        content_changes: vec![lsp_types::TextDocumentContentChangeEvent {
          range: Some(range),
          range_length: None,
          text: text.into(),
        }],
        text_document: lsp_types::VersionedTextDocumentIdentifier::new(
          Self::uri(),
          version,
        ),
      },
    )
  }

  fn close(self) -> Self {
    self.close_at(Self::uri())
  }

  fn close_at(self, uri: lsp_types::Url) -> Self {
    self.notification::<notification::DidCloseTextDocument>(
      lsp_types::DidCloseTextDocumentParams {
        text_document: lsp_types::TextDocumentIdentifier::new(uri),
      },
    )
  }

  fn diagnostics(
    self,
    version: Option<i32>,
    diagnostics: Vec<lsp_types::Diagnostic>,
  ) -> Self {
    self.diagnostics_at(Self::uri(), version, diagnostics)
  }

  fn diagnostics_at(
    self,
    uri: lsp_types::Url,
    version: Option<i32>,
    diagnostics: Vec<lsp_types::Diagnostic>,
  ) -> Self {
    self.expect(lsp_server::Notification::new(
      notification::PublishDiagnostics::METHOD.into(),
      lsp_types::PublishDiagnosticsParams {
        diagnostics,
        uri,
        version,
      },
    ))
  }

  fn expect(mut self, message: impl Into<lsp_server::Message>) -> Self {
    self
      .steps
      .last_mut()
      .unwrap()
      .expected
      .push(serde_json::to_value(message.into()).unwrap());

    self
  }

  fn hooks(grammar: &str, hooks: impl Hooks) -> Self {
    Self::language(grammar.parse::<Language>().unwrap(), hooks)
  }

  fn initialize(self) -> Self {
    self.initialize_with(lsp_types::InitializeParams::default())
  }

  fn initialize_with(self, params: lsp_types::InitializeParams) -> Self {
    let capabilities = self.capabilities.clone();

    self.request::<request::Initialize>(
      params,
      lsp_types::InitializeResult {
        capabilities,
        server_info: Some(lsp_types::ServerInfo {
          name: "langue".into(),
          version: Some(env!("CARGO_PKG_VERSION").into()),
        }),
      },
    )
  }

  fn initialized(self) -> Self {
    self.notification::<notification::Initialized>(
      lsp_types::InitializedParams {},
    )
  }

  fn language(language: Language, hooks: impl Hooks) -> Self {
    let capabilities = Server::capabilities(&language);

    let (sender, client) = crossbeam_channel::unbounded();

    Self {
      capabilities,
      client,
      server: Server::new(sender, language, hooks),
      steps: Vec::new(),
    }
  }

  fn new(grammar: &str) -> Self {
    Self::hooks(grammar, ())
  }

  fn notification<N: Notification>(self, params: N::Params) -> Self {
    self.step(lsp_server::Notification::new(N::METHOD.into(), params))
  }

  fn open(self, text: &str) -> Self {
    self.open_at(Self::uri(), text)
  }

  fn open_at(self, uri: lsp_types::Url, text: &str) -> Self {
    self.notification::<notification::DidOpenTextDocument>(
      lsp_types::DidOpenTextDocumentParams {
        text_document: lsp_types::TextDocumentItem::new(
          uri,
          "foo".into(),
          1,
          text.into(),
        ),
      },
    )
  }

  fn position(character: u32) -> lsp_types::TextDocumentPositionParams {
    lsp_types::TextDocumentPositionParams {
      position: lsp_types::Position::new(0, character),
      text_document: lsp_types::TextDocumentIdentifier::new(Self::uri()),
    }
  }

  fn range(start: u32, end: u32) -> lsp_types::Range {
    lsp_types::Range::new(
      lsp_types::Position::new(0, start),
      lsp_types::Position::new(0, end),
    )
  }

  fn registration(
    self,
    id: i32,
    params: lsp_types::RegistrationParams,
  ) -> Self {
    self.expect(lsp_server::Request::new(
      id.into(),
      request::RegisterCapability::METHOD.into(),
      params,
    ))
  }

  fn request<R: request::Request>(
    self,
    params: R::Params,
    expected: R::Result,
  ) -> Self {
    self.respond::<R>(params, Ok(expected))
  }

  fn respond<R: Request>(
    self,
    params: R::Params,
    expected: Result<R::Result, lsp_server::ResponseError>,
  ) -> Self {
    let id =
      lsp_server::RequestId::from(i32::try_from(self.steps.len()).unwrap());

    let response = match expected {
      Ok(result) => lsp_server::Response::new_ok(id.clone(), result),
      Err(error) => lsp_server::Response {
        id: id.clone(),
        response_result: Err(error),
      },
    };

    self
      .step(lsp_server::Request::new(id, R::METHOD.into(), params))
      .expect(response)
  }

  fn run(mut self) {
    for Step {
      effect,
      expected,
      message,
    } in self.steps
    {
      if let Some(effect) = effect {
        effect();
      }

      self.server.handle(Event::from(message));

      settle(&mut self.server);

      let actual = self
        .client
        .try_iter()
        .map(|message| serde_json::to_value(message).unwrap())
        .collect::<Vec<Value>>();

      assert_eq!(actual, expected);
    }
  }

  fn step(mut self, message: impl Into<lsp_server::Message>) -> Self {
    self.steps.push(Step {
      effect: None,
      expected: Vec::new(),
      message: message.into(),
    });

    self
  }

  fn uri() -> lsp_types::Url {
    "file:///foo".parse().unwrap()
  }

  fn watch(
    mut self,
    uri: lsp_types::Url,
    typ: lsp_types::FileChangeType,
    effect: impl FnOnce() + 'static,
  ) -> Self {
    self = self.notification::<notification::DidChangeWatchedFiles>(
      lsp_types::DidChangeWatchedFilesParams {
        changes: vec![lsp_types::FileEvent { typ, uri }],
      },
    );

    self.steps.last_mut().unwrap().effect = Some(Box::new(effect));

    self
  }
}

fn settle(server: &mut Server) {
  while server.requests.incoming.has_pending() {
    let response = server.pool.receiver().recv().unwrap();
    server.handle(Event::Task(response));
  }
}

const MEMBERS: &str = r"
  grammar foo;
  kind module: hoisted;
  kind variable: sequential;
  token name = /[a-z]+/;
  trivia space = /\s+/;
  Items = Item*;
  Item @inline = Module | Let | Use;
  Module @scope = 'mod' name @def(module, members) '{' Item* '}';
  Let = 'let' name @def(variable) ';';
  Use = 'use' name @ref(module | variable) ('.' name @ref(module | variable, member))* ';';
";

const NAMES: &str = r"
  grammar foo;
  kind bar: hoisted;
  token name = /[a-z]+/;
  trivia space = /\s+/;
  Items = (Def | Use)*;
  Def = 'def' name @def(bar);
  Use = 'use' name @ref(bar);
";

const PATHS: &str = r#"
  grammar foo;
  kind bar: hoisted @export;
  token name = /[a-z]+/;
  token path = /"[^"]*"/;
  trivia space = /\s+/;
  Items = (Import | Def | Use)*;
  Import = 'import' path @import;
  Def = 'def' name @def(bar);
  Use = 'use' name @ref(bar);
"#;

const TOKENS: &str = r"
  grammar foo;
  token bar = /[a-z]+/;
  token baz = /[0-9]+/ @highlight(number);
  trivia space = /\s+/;
  trivia comment = /#[^\n]*/;
  Qux = 'let' bar '=' baz;
";

#[test]
fn cancel() {
  let (sender, client) = crossbeam_channel::unbounded();

  let mut server = Server::new(sender, NAMES.parse::<Language>().unwrap(), ());

  server.phase = Phase::Initialized;

  for message in [
    json!({
      "id": 0,
      "method": "textDocument/hover",
      "params": {
        "textDocument": {"uri": "file:///foo"},
        "position": {"line": 0, "character": 0},
      },
    }),
    json!({"method": "$/cancelRequest", "params": {"id": 0}}),
    json!({"method": "$/cancelRequest", "params": {"id": 0}}),
  ] {
    server.handle(Event::from(
      serde_json::from_value::<lsp_server::Message>(message).unwrap(),
    ));
  }

  let response = server.pool.receiver().recv().unwrap();

  server.handle(Event::Task(response));

  assert_eq!(
    client
      .try_iter()
      .map(|message| serde_json::to_value(message).unwrap())
      .collect::<Vec<Value>>(),
    vec![json!({
      "id": 0,
      "error": {"code": -32800, "message": "canceled by client"},
    })],
  );
}

#[test]
fn capabilities() {
  assert_eq!(
    Server::capabilities(&NAMES.parse::<Language>().unwrap()),
    lsp_types::ServerCapabilities {
      call_hierarchy_provider: Some(
        lsp_types::CallHierarchyServerCapability::Simple(true),
      ),
      code_action_provider: Some(
        lsp_types::CodeActionProviderCapability::Simple(true),
      ),
      completion_provider: Some(lsp_types::CompletionOptions::default()),
      definition_provider: Some(lsp_types::OneOf::Left(true)),
      document_formatting_provider: Some(lsp_types::OneOf::Left(true)),
      document_range_formatting_provider: Some(lsp_types::OneOf::Left(true)),
      document_highlight_provider: Some(lsp_types::OneOf::Left(true)),
      document_link_provider: Some(lsp_types::DocumentLinkOptions {
        resolve_provider: Some(false),
        work_done_progress_options: lsp_types::WorkDoneProgressOptions::default(
        ),
      }),
      document_symbol_provider: Some(lsp_types::OneOf::Left(true)),
      folding_range_provider: Some(
        lsp_types::FoldingRangeProviderCapability::Simple(true),
      ),
      hover_provider: Some(lsp_types::HoverProviderCapability::Simple(true)),
      linked_editing_range_provider: Some(
        lsp_types::LinkedEditingRangeServerCapabilities::Simple(true),
      ),
      references_provider: Some(lsp_types::OneOf::Left(true)),
      rename_provider: Some(lsp_types::OneOf::Right(
        lsp_types::RenameOptions {
          prepare_provider: Some(true),
          work_done_progress_options:
            lsp_types::WorkDoneProgressOptions::default(),
        },
      )),
      selection_range_provider: Some(
        lsp_types::SelectionRangeProviderCapability::Simple(true),
      ),
      semantic_tokens_provider: Some(
        lsp_types::SemanticTokensServerCapabilities::SemanticTokensOptions(
          lsp_types::SemanticTokensOptions {
            full: Some(lsp_types::SemanticTokensFullOptions::Delta {
              delta: Some(true),
            }),
            legend: lsp_types::SemanticTokensLegend {
              token_modifiers: vec![
                lsp_types::SemanticTokenModifier::DECLARATION,
              ],
              token_types: vec!["bar".into(), "keyword".into()],
            },
            range: Some(true),
            ..lsp_types::SemanticTokensOptions::default()
          },
        ),
      ),
      text_document_sync: Some(lsp_types::TextDocumentSyncCapability::Kind(
        lsp_types::TextDocumentSyncKind::INCREMENTAL,
      )),
      workspace_symbol_provider: Some(lsp_types::OneOf::Left(true)),
      ..lsp_types::ServerCapabilities::default()
    },
  );
}

#[test]
fn checker() {
  Test::hooks(include_str!("../../../examples/langue.langue"), Checker)
    .initialize()
    .open("grammar foo; Bar = 'baz' | 'baz';")
    .diagnostics(
      Some(1),
      vec![lsp_types::Diagnostic {
        code: Some(lsp_types::NumberOrString::String(
          "ambiguous_alternatives".into(),
        )),
        message: "ambiguous alternatives: both can begin with `'baz' end of file`\n\nhelp: merge the shared beginning into one alternative, such as `a (b | c)` instead of `a b | a c`, or remove one of them".into(),
        range: Test::range(27, 32),
        related_information: Some(vec![
          lsp_types::DiagnosticRelatedInformation {
            location: lsp_types::Location::new(
              Test::uri(),
              Test::range(19, 24),
            ),
            message: "conflicting alternative".into(),
          },
        ]),
        severity: Some(lsp_types::DiagnosticSeverity::ERROR),
        source: Some("langue".into()),
        ..lsp_types::Diagnostic::default()
      }],
    )
    .run();
}

#[test]
fn call_hierarchy() {
  let bar = "file:///bar".parse::<lsp_types::Url>().unwrap();

  let item = |uri: &lsp_types::Url, name: &str, node: (u32, u32), at: u32| {
    lsp_types::CallHierarchyItem {
      data: None,
      detail: None,
      kind: lsp_types::SymbolKind::VARIABLE,
      name: name.into(),
      range: Test::range(node.0, node.1),
      selection_range: Test::range(at, at + 1),
      tags: None,
      uri: uri.clone(),
    }
  };

  let a = item(&Test::uri(), "a", (0, 15), 4);
  let b = item(&Test::uri(), "b", (16, 37), 20);
  let c = item(&bar, "c", (0, 15), 4);

  Test::new(
    r"
      grammar foo;
      kind bar: hoisted @export;
      token name = /[a-z]+/;
      trivia space = /\s+/;
      Items = Def*;
      Def @scope = 'def' name @def(bar, outer) '{' Use* '}';
      Use = 'use' name @ref(bar);
    ",
  )
  .initialize()
  .open("def a { use b } def b { use b use a }")
  .diagnostics(Some(1), Vec::new())
  .open_at(bar.clone(), "def c { use a }")
  .diagnostics_at(bar, Some(1), Vec::new())
  .diagnostics(Some(1), Vec::new())
  .request::<request::CallHierarchyPrepare>(
    lsp_types::CallHierarchyPrepareParams {
      text_document_position_params: Test::position(34),
      work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
    },
    Some(vec![a.clone()]),
  )
  .request::<request::CallHierarchyIncomingCalls>(
    lsp_types::CallHierarchyIncomingCallsParams {
      item: a,
      partial_result_params: lsp_types::PartialResultParams::default(),
      work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
    },
    Some(vec![
      lsp_types::CallHierarchyIncomingCall {
        from: c,
        from_ranges: vec![Test::range(12, 13)],
      },
      lsp_types::CallHierarchyIncomingCall {
        from: b.clone(),
        from_ranges: vec![Test::range(34, 35)],
      },
    ]),
  )
  .request::<request::CallHierarchyOutgoingCalls>(
    lsp_types::CallHierarchyOutgoingCallsParams {
      item: b.clone(),
      partial_result_params: lsp_types::PartialResultParams::default(),
      work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
    },
    Some(vec![
      lsp_types::CallHierarchyOutgoingCall {
        from_ranges: vec![Test::range(28, 29)],
        to: b,
      },
      lsp_types::CallHierarchyOutgoingCall {
        from_ranges: vec![Test::range(34, 35)],
        to: item(&Test::uri(), "a", (0, 15), 4),
      },
    ]),
  )
  .run();
}

#[test]
fn code_action() {
  struct Foo;

  impl Hooks for Foo {
    fn validate(
      &self,
      _semantics: &Semantics,
      diagnostics: &mut Vec<Diagnostic>,
    ) {
      diagnostics.push(Diagnostic::new("bar", 4..5).fix(
        "baz",
        vec![Edit {
          range: 4..5,
          text: "qux".into(),
        }],
      ));
    }
  }

  let diagnostic = lsp_types::Diagnostic {
    message: "bar".into(),
    range: Test::range(4, 5),
    severity: Some(lsp_types::DiagnosticSeverity::ERROR),
    source: Some("langue".into()),
    ..lsp_types::Diagnostic::default()
  };

  let params = |range| lsp_types::CodeActionParams {
    context: lsp_types::CodeActionContext::default(),
    partial_result_params: lsp_types::PartialResultParams::default(),
    range,
    text_document: lsp_types::TextDocumentIdentifier::new(Test::uri()),
    work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
  };

  Test::hooks(NAMES, Foo)
    .initialize()
    .open("def a")
    .diagnostics(Some(1), vec![diagnostic.clone()])
    .request::<request::CodeActionRequest>(
      params(Test::range(5, 5)),
      Some(vec![lsp_types::CodeActionOrCommand::CodeAction(
        lsp_types::CodeAction {
          diagnostics: Some(vec![diagnostic]),
          edit: Some(lsp_types::WorkspaceEdit::new(HashMap::from([(
            Test::uri(),
            vec![lsp_types::TextEdit::new(Test::range(4, 5), "qux".into())],
          )]))),
          is_preferred: Some(true),
          kind: Some(lsp_types::CodeActionKind::QUICKFIX),
          title: "baz".into(),
          ..lsp_types::CodeAction::default()
        },
      )]),
    )
    .request::<request::CodeActionRequest>(
      params(Test::range(0, 3)),
      Some(Vec::new()),
    )
    .run();
}

#[test]
fn code_action_extract() {
  Test::new(
    r"
      grammar foo;
      kind bar: sequential;
      token int = /[0-9]+/;
      token name = /[a-z]+/;
      trivia space = /\s+/;
      Items = (Let | Use)*;
      Let = 'let' name @def(bar) '=' Expr;
      Use = 'use' Expr;
      Expr =
        | Add: Expr '+' Expr @prec(1, left)
        | Int: int
        | Name: name @ref(bar);
    ",
  )
  .initialize()
  .open("let a = 1 use 1 + a")
  .diagnostics(Some(1), Vec::new())
  .request::<request::CodeActionRequest>(
    lsp_types::CodeActionParams {
      context: lsp_types::CodeActionContext::default(),
      partial_result_params: lsp_types::PartialResultParams::default(),
      range: Test::range(14, 19),
      text_document: lsp_types::TextDocumentIdentifier::new(Test::uri()),
      work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
    },
    Some(vec![lsp_types::CodeActionOrCommand::CodeAction(
      lsp_types::CodeAction {
        edit: Some(lsp_types::WorkspaceEdit::new(HashMap::from([(
          Test::uri(),
          vec![
            lsp_types::TextEdit::new(
              Test::range(10, 10),
              "let value = 1 + a ".into(),
            ),
            lsp_types::TextEdit::new(Test::range(14, 19), "value".into()),
          ],
        )]))),
        kind: Some(lsp_types::CodeActionKind::REFACTOR_EXTRACT),
        title: "Extract into `value`".into(),
        ..lsp_types::CodeAction::default()
      },
    )]),
  )
  .run();
}

#[test]
fn code_action_import() {
  let uri =
    |name: &str| format!("file:///{name}").parse::<lsp_types::Url>().unwrap();

  let undefined = |start| lsp_types::Diagnostic {
    code: Some(lsp_types::NumberOrString::String("undefined_name".into())),
    message: "undefined bar `b`".into(),
    range: Test::range(start, start + 1),
    severity: Some(lsp_types::DiagnosticSeverity::ERROR),
    source: Some("langue".into()),
    ..lsp_types::Diagnostic::default()
  };

  let params = |name: &str, start| lsp_types::CodeActionParams {
    context: lsp_types::CodeActionContext::default(),
    partial_result_params: lsp_types::PartialResultParams::default(),
    range: Test::range(start, start),
    text_document: lsp_types::TextDocumentIdentifier::new(uri(name)),
    work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
  };

  let action = |name: &str, start, edit: lsp_types::TextEdit| {
    Some(vec![lsp_types::CodeActionOrCommand::CodeAction(
      lsp_types::CodeAction {
        diagnostics: Some(vec![undefined(start)]),
        edit: Some(lsp_types::WorkspaceEdit::new(HashMap::from([(
          uri(name),
          vec![edit],
        )]))),
        is_preferred: Some(true),
        kind: Some(lsp_types::CodeActionKind::QUICKFIX),
        title: "Import `b` from `b`".into(),
        ..lsp_types::CodeAction::default()
      },
    )])
  };

  Test::new(PATHS)
    .initialize()
    .open_at(uri("a"), "def a")
    .diagnostics_at(uri("a"), Some(1), Vec::new())
    .open_at(uri("b"), "def b")
    .diagnostics_at(uri("b"), Some(1), Vec::new())
    .open_at(uri("e"), "use b")
    .diagnostics_at(uri("e"), Some(1), vec![undefined(4)])
    .request::<request::CodeActionRequest>(
      params("e", 4),
      action(
        "e",
        4,
        lsp_types::TextEdit::new(Test::range(0, 0), "import \"b\"\n".into()),
      ),
    )
    .open_at(uri("c"), "import \"a\" use a")
    .diagnostics_at(uri("c"), Some(1), Vec::new())
    .open_at(uri("d"), "import \"a\" use a use b")
    .diagnostics_at(uri("d"), Some(1), vec![undefined(21)])
    .request::<request::CodeActionRequest>(
      params("d", 21),
      action(
        "d",
        21,
        lsp_types::TextEdit::new(Test::range(10, 10), "\nimport \"b\"".into()),
      ),
    )
    .run();
}

#[test]
fn code_action_import_invalid() {
  let uri =
    |name: &str| format!("file:///{name}").parse::<lsp_types::Url>().unwrap();

  Test::new(&PATHS.replace(
    "Items = (Import | Def | Use)*",
    "Items = 'module' Import* (Def | Use)*",
  ))
  .initialize()
  .open_at(uri("a"), "module def a")
  .diagnostics_at(uri("a"), Some(1), Vec::new())
  .open_at(uri("b"), "module import \"a\" use a")
  .diagnostics_at(uri("b"), Some(1), Vec::new())
  .open_at(uri("c"), "module use a")
  .diagnostics_at(
    uri("c"),
    Some(1),
    vec![lsp_types::Diagnostic {
      code: Some(lsp_types::NumberOrString::String("undefined_name".into())),
      message: "undefined bar `a`".into(),
      range: Test::range(11, 12),
      severity: Some(lsp_types::DiagnosticSeverity::ERROR),
      source: Some("langue".into()),
      ..lsp_types::Diagnostic::default()
    }],
  )
  .request::<request::CodeActionRequest>(
    lsp_types::CodeActionParams {
      context: lsp_types::CodeActionContext::default(),
      partial_result_params: lsp_types::PartialResultParams::default(),
      range: Test::range(11, 11),
      text_document: lsp_types::TextDocumentIdentifier::new(uri("c")),
      work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
    },
    Some(Vec::new()),
  )
  .run();
}

#[test]
fn code_action_inline() {
  Test::new(
    r"
      grammar foo;
      kind bar: sequential;
      token int = /[0-9]+/;
      token name = /[a-z]+/;
      trivia space = /\s+/;
      Items = (Let | Use)*;
      Let = 'let' name @def(bar) '=' Value;
      Use = 'use' Value;
      Value = Int | Name;
      Int = int;
      Name = name @ref(bar);
    ",
  )
  .initialize()
  .open("let a = 1 use a")
  .diagnostics(Some(1), Vec::new())
  .request::<request::CodeActionRequest>(
    lsp_types::CodeActionParams {
      context: lsp_types::CodeActionContext::default(),
      partial_result_params: lsp_types::PartialResultParams::default(),
      range: Test::range(4, 4),
      text_document: lsp_types::TextDocumentIdentifier::new(Test::uri()),
      work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
    },
    Some(vec![lsp_types::CodeActionOrCommand::CodeAction(
      lsp_types::CodeAction {
        edit: Some(lsp_types::WorkspaceEdit::new(HashMap::from([(
          Test::uri(),
          vec![
            lsp_types::TextEdit::new(Test::range(0, 10), String::new()),
            lsp_types::TextEdit::new(Test::range(14, 15), "1".into()),
          ],
        )]))),
        kind: Some(lsp_types::CodeActionKind::REFACTOR_INLINE),
        title: "Inline `a`".into(),
        ..lsp_types::CodeAction::default()
      },
    )]),
  )
  .run();
}

#[test]
fn code_action_move() {
  let uri =
    |name: &str| format!("file:///{name}").parse::<lsp_types::Url>().unwrap();

  let edit = |start, end, text: &str| {
    lsp_types::TextEdit::new(Test::range(start, end), text.into())
  };

  let action = |target: &str, edit| {
    lsp_types::CodeActionOrCommand::CodeAction(lsp_types::CodeAction {
      edit: Some(edit),
      kind: Some(lsp_types::CodeActionKind::new("refactor.move")),
      title: format!("Move `c` to `{target}`"),
      ..lsp_types::CodeAction::default()
    })
  };

  let change = |name: &str, edits: Vec<lsp_types::TextEdit>| {
    lsp_types::DocumentChangeOperation::Edit(lsp_types::TextDocumentEdit {
      edits: edits.into_iter().map(lsp_types::OneOf::Left).collect(),
      text_document: lsp_types::OptionalVersionedTextDocumentIdentifier {
        uri: uri(name),
        version: None,
      },
    })
  };

  Test::new(PATHS)
    .initialize_with(lsp_types::InitializeParams {
      capabilities: lsp_types::ClientCapabilities {
        workspace: Some(lsp_types::WorkspaceClientCapabilities {
          workspace_edit: Some(lsp_types::WorkspaceEditClientCapabilities {
            resource_operations: Some(vec![
              lsp_types::ResourceOperationKind::Create,
            ]),
            ..lsp_types::WorkspaceEditClientCapabilities::default()
          }),
          ..lsp_types::WorkspaceClientCapabilities::default()
        }),
        ..lsp_types::ClientCapabilities::default()
      },
      ..lsp_types::InitializeParams::default()
    })
    .open_at(uri("a.foo"), "def c def d")
    .diagnostics_at(uri("a.foo"), Some(1), Vec::new())
    .open_at(uri("b.foo"), "import \"a.foo\" use c")
    .diagnostics_at(uri("b.foo"), Some(1), Vec::new())
    .request::<request::CodeActionRequest>(
      lsp_types::CodeActionParams {
        context: lsp_types::CodeActionContext::default(),
        partial_result_params: lsp_types::PartialResultParams::default(),
        range: Test::range(4, 4),
        text_document: lsp_types::TextDocumentIdentifier::new(uri("a.foo")),
        work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
      },
      Some(vec![
        action(
          "b.foo",
          lsp_types::WorkspaceEdit::new(HashMap::from([
            (uri("a.foo"), vec![edit(0, 6, "")]),
            (uri("b.foo"), vec![edit(0, 15, ""), edit(20, 20, "\ndef c")]),
          ])),
        ),
        action(
          "c.foo",
          lsp_types::WorkspaceEdit {
            document_changes: Some(lsp_types::DocumentChanges::Operations(
              vec![
                lsp_types::DocumentChangeOperation::Op(
                  lsp_types::ResourceOp::Create(lsp_types::CreateFile {
                    annotation_id: None,
                    options: None,
                    uri: uri("c.foo"),
                  }),
                ),
                change("a.foo", vec![edit(0, 6, "")]),
                change(
                  "b.foo",
                  vec![edit(0, 0, "import \"c.foo\"\n"), edit(0, 15, "")],
                ),
                change("c.foo", vec![edit(0, 0, "def c\n")]),
              ],
            )),
            ..lsp_types::WorkspaceEdit::default()
          },
        ),
      ]),
    )
    .run();
}

#[test]
fn code_action_repair() {
  let diagnostic = lsp_types::Diagnostic {
    message: "expected `name`, found end of file".into(),
    range: Test::range(3, 3),
    severity: Some(lsp_types::DiagnosticSeverity::ERROR),
    source: Some("langue".into()),
    ..lsp_types::Diagnostic::default()
  };

  Test::new(NAMES)
    .initialize()
    .open("def")
    .diagnostics(Some(1), vec![diagnostic.clone()])
    .request::<request::CodeActionRequest>(
      lsp_types::CodeActionParams {
        context: lsp_types::CodeActionContext::default(),
        partial_result_params: lsp_types::PartialResultParams::default(),
        range: Test::range(3, 3),
        text_document: lsp_types::TextDocumentIdentifier::new(Test::uri()),
        work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
      },
      Some(vec![lsp_types::CodeActionOrCommand::CodeAction(
        lsp_types::CodeAction {
          diagnostics: Some(vec![diagnostic]),
          edit: Some(lsp_types::WorkspaceEdit::new(HashMap::from([(
            Test::uri(),
            vec![lsp_types::TextEdit::new(Test::range(3, 3), " b".into())],
          )]))),
          is_preferred: Some(true),
          kind: Some(lsp_types::CodeActionKind::QUICKFIX),
          title: "Insert `name` `b`".into(),
          ..lsp_types::CodeAction::default()
        },
      )]),
    )
    .run();
}

#[test]
fn coalesce() {
  fn change(
    version: i32,
    range: lsp_types::Range,
    text: &str,
  ) -> lsp_server::Message {
    lsp_server::Notification::new(
      notification::DidChangeTextDocument::METHOD.into(),
      lsp_types::DidChangeTextDocumentParams {
        content_changes: vec![lsp_types::TextDocumentContentChangeEvent {
          range: Some(range),
          range_length: None,
          text: text.into(),
        }],
        text_document: lsp_types::VersionedTextDocumentIdentifier::new(
          Test::uri(),
          version,
        ),
      },
    )
    .into()
  }

  fn publish(version: i32) -> lsp_server::Notification {
    lsp_server::Notification::new(
      notification::PublishDiagnostics::METHOD.into(),
      lsp_types::PublishDiagnosticsParams {
        diagnostics: Vec::new(),
        uri: Test::uri(),
        version: Some(version),
      },
    )
  }

  let (client, receiver) = crossbeam_channel::unbounded();

  let (sender, output) = crossbeam_channel::unbounded();

  for message in [
    lsp_server::Request::new(
      0.into(),
      request::Initialize::METHOD.into(),
      lsp_types::InitializeParams::default(),
    )
    .into(),
    lsp_server::Notification::new(
      notification::Initialized::METHOD.into(),
      lsp_types::InitializedParams {},
    )
    .into(),
    lsp_server::Notification::new(
      notification::DidOpenTextDocument::METHOD.into(),
      lsp_types::DidOpenTextDocumentParams {
        text_document: lsp_types::TextDocumentItem::new(
          Test::uri(),
          "foo".into(),
          1,
          "def a".into(),
        ),
      },
    )
    .into(),
    change(2, Test::range(5, 5), " use b"),
    change(3, Test::range(11, 11), "c"),
    change(4, Test::range(10, 12), "a"),
    lsp_server::Notification::new(notification::Exit::METHOD.into(), ()).into(),
  ] {
    client.send(message).unwrap();
  }

  Server::new(sender, NAMES.parse::<Language>().unwrap(), ()).serve(&receiver);

  assert_eq!(
    output
      .try_iter()
      .filter_map(|message| match message {
        Outgoing::Message(lsp_server::Message::Notification(notification)) => {
          Some(notification)
        }
        _ => None,
      })
      .map(|notification| serde_json::to_value(notification).unwrap())
      .collect::<Vec<Value>>(),
    [publish(1), publish(4)]
      .map(|notification| serde_json::to_value(notification).unwrap()),
  );
}

#[test]
fn completion() {
  fn params(character: u32) -> lsp_types::CompletionParams {
    lsp_types::CompletionParams {
      context: None,
      partial_result_params: lsp_types::PartialResultParams::default(),
      text_document_position: Test::position(character),
      work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
    }
  }

  let name = lsp_types::CompletionItem {
    detail: Some("bar".into()),
    label: "a".into(),
    ..lsp_types::CompletionItem::default()
  };

  let keyword = |label: &str| lsp_types::CompletionItem {
    kind: Some(lsp_types::CompletionItemKind::KEYWORD),
    label: label.into(),
    ..lsp_types::CompletionItem::default()
  };

  Test::new(NAMES)
    .initialize()
    .open("def a u")
    .diagnostics(
      Some(1),
      vec![lsp_types::Diagnostic {
        message:
          "expected one of `'def'`, `'use'`, end of file, found `name` `u`"
            .into(),
        range: Test::range(6, 7),
        severity: Some(lsp_types::DiagnosticSeverity::ERROR),
        source: Some("langue".into()),
        ..lsp_types::Diagnostic::default()
      }],
    )
    .request::<request::Completion>(
      params(7),
      Some(lsp_types::CompletionResponse::Array(vec![
        name.clone(),
        keyword("def"),
        keyword("use"),
      ])),
    )
    .request::<request::Completion>(
      params(4),
      Some(lsp_types::CompletionResponse::Array(vec![name])),
    )
    .run();
}

#[test]
fn completion_import_path() {
  let a = "file:///a".parse::<lsp_types::Url>().unwrap();

  Test::new(PATHS)
    .initialize()
    .open_at(a.clone(), "def a")
    .diagnostics_at(a, Some(1), Vec::new())
    .open("import \"a\" use a")
    .diagnostics(Some(1), Vec::new())
    .request::<request::Completion>(
      lsp_types::CompletionParams {
        context: None,
        partial_result_params: lsp_types::PartialResultParams::default(),
        text_document_position: Test::position(8),
        work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
      },
      Some(lsp_types::CompletionResponse::Array(vec![
        lsp_types::CompletionItem {
          kind: Some(lsp_types::CompletionItemKind::FILE),
          label: "a".into(),
          text_edit: Some(lsp_types::CompletionTextEdit::Edit(
            lsp_types::TextEdit::new(Test::range(8, 9), "a".into()),
          )),
          ..lsp_types::CompletionItem::default()
        },
      ])),
    )
    .run();
}

#[test]
fn completion_anchored() {
  Test::new(
    r"
    grammar foo;
    kind field: hoisted;
    kind type: hoisted;
    token name = /[a-z]+/;
    trivia space = /\s+/;
    Items = Item*;
    Item @inline = Struct | New;
    Struct @scope = 'struct' name @def(type, members) '{' Field* '}';
    Field = name @def(field) ';';
    New = 'new' ty:name @ref(type) '{' Init* '}';
    Init = name @ref(field, in: ty) ';';
  ",
  )
  .initialize()
  .open("struct a { b; } new a { ")
  .diagnostics(
    Some(1),
    vec![lsp_types::Diagnostic {
      message: "expected `'}'`, found end of file".into(),
      range: Test::range(24, 24),
      severity: Some(lsp_types::DiagnosticSeverity::ERROR),
      source: Some("langue".into()),
      ..lsp_types::Diagnostic::default()
    }],
  )
  .request::<request::Completion>(
    lsp_types::CompletionParams {
      context: None,
      partial_result_params: lsp_types::PartialResultParams::default(),
      text_document_position: Test::position(24),
      work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
    },
    Some(lsp_types::CompletionResponse::Array(vec![
      lsp_types::CompletionItem {
        detail: Some("field".into()),
        label: "b".into(),
        ..lsp_types::CompletionItem::default()
      },
    ])),
  )
  .run();
}

#[test]
fn completion_builtins() {
  let item = |label: &str| lsp_types::CompletionItem {
    detail: Some("bar".into()),
    label: label.into(),
    ..lsp_types::CompletionItem::default()
  };

  Test::new(
    r"
    grammar foo;
    kind bar: hoisted @builtin(c | b);
    token name = /[a-z]+/;
    trivia space = /\s+/;
    Items = (Def | Use)*;
    Def = 'def' name @def(bar);
    Use = 'use' name @ref(bar);
  ",
  )
  .initialize()
  .open("def a use ")
  .diagnostics(
    Some(1),
    vec![lsp_types::Diagnostic {
      message: "expected `name`, found end of file".into(),
      range: Test::range(10, 10),
      severity: Some(lsp_types::DiagnosticSeverity::ERROR),
      source: Some("langue".into()),
      ..lsp_types::Diagnostic::default()
    }],
  )
  .request::<request::Completion>(
    lsp_types::CompletionParams {
      context: None,
      partial_result_params: lsp_types::PartialResultParams::default(),
      text_document_position: Test::position(10),
      work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
    },
    Some(lsp_types::CompletionResponse::Array(vec![
      item("a"),
      item("b"),
      item("c"),
    ])),
  )
  .run();
}

#[test]
fn diagnostics() {
  Test::new("grammar foo; token bar = /[a-z]+/; Baz = bar;")
    .initialize()
    .open("a;")
    .diagnostics(
      Some(1),
      vec![lsp_types::Diagnostic {
        message: "expected end of file, found `;`".into(),
        range: lsp_types::Range::new(
          lsp_types::Position::new(0, 1),
          lsp_types::Position::new(0, 2),
        ),
        severity: Some(lsp_types::DiagnosticSeverity::ERROR),
        source: Some("langue".into()),
        ..lsp_types::Diagnostic::default()
      }],
    )
    .change(2, Test::range(1, 2), "")
    .diagnostics(Some(2), Vec::new())
    .close()
    .diagnostics(None, Vec::new())
    .run();
}

#[test]
fn document_highlight() {
  Test::new(NAMES)
    .initialize()
    .open("def a use a")
    .diagnostics(Some(1), Vec::new())
    .request::<request::DocumentHighlightRequest>(
      lsp_types::DocumentHighlightParams {
        partial_result_params: lsp_types::PartialResultParams::default(),
        text_document_position_params: Test::position(4),
        work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
      },
      Some(vec![
        lsp_types::DocumentHighlight {
          kind: Some(lsp_types::DocumentHighlightKind::WRITE),
          range: Test::range(4, 5),
        },
        lsp_types::DocumentHighlight {
          kind: Some(lsp_types::DocumentHighlightKind::READ),
          range: Test::range(10, 11),
        },
      ]),
    )
    .run();
}

#[test]
fn document_symbol() {
  #[expect(deprecated)]
  fn symbol(
    name: &str,
    kind: lsp_types::SymbolKind,
    range: (u32, u32),
    selection_range: (u32, u32),
    children: Vec<lsp_types::DocumentSymbol>,
  ) -> lsp_types::DocumentSymbol {
    lsp_types::DocumentSymbol {
      children: Some(children),
      deprecated: None,
      detail: None,
      kind,
      name: name.into(),
      range: Test::range(range.0, range.1),
      selection_range: Test::range(selection_range.0, selection_range.1),
      tags: None,
    }
  }

  Test::new(
    r"
    grammar foo;
    kind function: hoisted;
    kind variable: sequential;
    token name = /[a-z]+/;
    trivia space = /\s+/;
    Items = Item*;
    Item @inline = Function | Let | Block;
    Function @scope = 'fn' name @def(function, outer) '{' Item* '}';
    Let = 'let' name @def(variable) ';';
    Block @scope = '{' Item* '}';
  ",
  )
  .initialize()
  .open("fn a { let b; { let c; } } let d;")
  .diagnostics(Some(1), Vec::new())
  .request::<request::DocumentSymbolRequest>(
    lsp_types::DocumentSymbolParams {
      partial_result_params: lsp_types::PartialResultParams::default(),
      text_document: lsp_types::TextDocumentIdentifier::new(Test::uri()),
      work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
    },
    Some(lsp_types::DocumentSymbolResponse::Nested(vec![
      symbol(
        "a",
        lsp_types::SymbolKind::FUNCTION,
        (0, 26),
        (3, 4),
        vec![
          symbol(
            "b",
            lsp_types::SymbolKind::VARIABLE,
            (7, 13),
            (11, 12),
            Vec::new(),
          ),
          symbol(
            "c",
            lsp_types::SymbolKind::VARIABLE,
            (16, 22),
            (20, 21),
            Vec::new(),
          ),
        ],
      ),
      symbol(
        "d",
        lsp_types::SymbolKind::VARIABLE,
        (27, 33),
        (31, 32),
        Vec::new(),
      ),
    ])),
  )
  .run();
}

#[test]
fn checker_imports() {
  let directory = tempfile::TempDir::new().unwrap();

  fs::write(
    directory.path().join("bar.langue"),
    "grammar bar; token baz = /a/; token baz = /b/;",
  )
  .unwrap();

  let foo = lsp_types::Url::from_file_path(directory.path().join("foo.langue"))
    .unwrap();

  Test::hooks(include_str!("../../../examples/langue.langue"), Checker)
    .initialize()
    .open_at(foo.clone(), "grammar foo; import 'bar.langue'; Qux = baz;")
    .diagnostics_at(
      foo,
      Some(1),
      vec![lsp_types::Diagnostic {
        code: Some(lsp_types::NumberOrString::String(
          "duplicate_definition".into(),
        )),
        message: "bar.langue: duplicate definition of `baz`".into(),
        range: Test::range(20, 32),
        severity: Some(lsp_types::DiagnosticSeverity::ERROR),
        source: Some("langue".into()),
        ..lsp_types::Diagnostic::default()
      }],
    )
    .run();
}

#[test]
fn diagnostics_injection() {
  let mut language = r"
    grammar foo;
    token bar = /<[^>]*>/ @inject(baz);
    trivia space = / /;
    Qux = bar*;
  "
  .parse::<Language>()
  .unwrap();

  language.embed(
    "baz",
    NAMES
      .replace("Items = (Def | Use)*", "Items = '<' (Def | Use)* '>'")
      .parse::<Language>()
      .unwrap(),
  );

  let diagnostics = |offset: u32| {
    vec![
      lsp_types::Diagnostic {
        code: Some(lsp_types::NumberOrString::String("undefined_name".into())),
        message: "undefined bar `a`".into(),
        range: Test::range(5 + offset, 6 + offset),
        severity: Some(lsp_types::DiagnosticSeverity::ERROR),
        source: Some("langue".into()),
        ..lsp_types::Diagnostic::default()
      },
      lsp_types::Diagnostic {
        message: "expected `name`, found `>`".into(),
        range: Test::range(12 + offset, 13 + offset),
        severity: Some(lsp_types::DiagnosticSeverity::ERROR),
        source: Some("langue".into()),
        ..lsp_types::Diagnostic::default()
      },
    ]
  };

  Test::language(language, ())
    .initialize()
    .open("<use a> <def>")
    .diagnostics(Some(1), diagnostics(0))
    .change(2, Test::range(0, 0), " ")
    .diagnostics(Some(2), diagnostics(1))
    .run();
}

#[test]
fn diagnostics_injection_nested() {
  let mut language = r"
    grammar foo;
    token bar = /<[^>]*>/ @inject(baz);
    Qux = bar;
  "
  .parse::<Language>()
  .unwrap();

  let mut baz = r"
    grammar baz;
    token quux = /\[[^\]]*\]/ @inject(corge);
    Garply = '<' quux '>';
  "
  .parse::<Language>()
  .unwrap();

  baz.embed(
    "corge",
    NAMES
      .replace("Items = (Def | Use)*", "Items = '[' (Def | Use)* ']'")
      .parse::<Language>()
      .unwrap(),
  );

  language.embed("baz", baz);

  Test::language(language, ())
    .initialize()
    .open("<[use a]>")
    .diagnostics(
      Some(1),
      vec![lsp_types::Diagnostic {
        code: Some(lsp_types::NumberOrString::String("undefined_name".into())),
        message: "undefined bar `a`".into(),
        range: Test::range(6, 7),
        severity: Some(lsp_types::DiagnosticSeverity::ERROR),
        source: Some("langue".into()),
        ..lsp_types::Diagnostic::default()
      }],
    )
    .run();
}

#[test]
fn injection_rename() {
  fn params(new_name: &str) -> lsp_types::RenameParams {
    lsp_types::RenameParams {
      new_name: new_name.into(),
      text_document_position: Test::position(19),
      work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
    }
  }

  let mut language = r"
    grammar foo;
    token bar = /<[^>]*>/ @inject(baz);
    trivia space = / /;
    Qux = bar*;
  "
  .parse::<Language>()
  .unwrap();

  language.embed(
    "baz",
    NAMES
      .replace("hoisted", "hoisted @export")
      .replace("Items = (Def | Use)*", "Items = '<' (Def | Use)* '>'")
      .parse::<Language>()
      .unwrap(),
  );

  let error = |message: &str| {
    Err(lsp_server::ResponseError {
      code: lsp_server::ErrorCode::InvalidParams as i32,
      data: None,
      message: message.into(),
    })
  };

  Test::language(language, ())
    .initialize()
    .open("<def a def c> <use a>")
    .diagnostics(Some(1), Vec::new())
    .request::<request::PrepareRenameRequest>(
      Test::position(19),
      Some(lsp_types::PrepareRenameResponse::Range(Test::range(19, 20))),
    )
    .request::<request::Rename>(
      params("b"),
      Some(lsp_types::WorkspaceEdit::new(HashMap::from([(
        Test::uri(),
        vec![
          lsp_types::TextEdit::new(Test::range(5, 6), "b".into()),
          lsp_types::TextEdit::new(Test::range(19, 20), "b".into()),
        ],
      )]))),
    )
    .respond::<request::Rename>(
      params("use"),
      error("`use` is not a valid `name`"),
    )
    .respond::<request::Rename>(
      params("c"),
      error("`c` would be defined twice"),
    )
    .run();
}

#[test]
fn injection_runs() {
  let mut language = r"
    grammar foo;
    token bar = /<[^>]*>/ @inject(baz);
    trivia space = / /;
    Qux = bar*;
  "
  .parse::<Language>()
  .unwrap();

  language.embed(
    "baz",
    NAMES
      .replace("hoisted", "hoisted @export")
      .replace("Items = (Def | Use)*", "Items = '<' (Def | Use)* '>'")
      .parse::<Language>()
      .unwrap(),
  );

  Test::language(language, ())
    .initialize()
    .open("<def a> <use a>")
    .diagnostics(Some(1), Vec::new())
    .request::<request::HoverRequest>(
      lsp_types::HoverParams {
        text_document_position_params: Test::position(13),
        work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
      },
      Some(lsp_types::Hover {
        contents: lsp_types::HoverContents::Markup(lsp_types::MarkupContent {
          kind: lsp_types::MarkupKind::PlainText,
          value: "bar a".into(),
        }),
        range: Some(Test::range(13, 14)),
      }),
    )
    .request::<request::GotoDefinition>(
      lsp_types::GotoDefinitionParams {
        partial_result_params: lsp_types::PartialResultParams::default(),
        text_document_position_params: Test::position(13),
        work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
      },
      Some(lsp_types::GotoDefinitionResponse::Scalar(
        lsp_types::Location::new(Test::uri(), Test::range(5, 6)),
      )),
    )
    .request::<request::References>(
      lsp_types::ReferenceParams {
        context: lsp_types::ReferenceContext {
          include_declaration: false,
        },
        partial_result_params: lsp_types::PartialResultParams::default(),
        text_document_position: Test::position(5),
        work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
      },
      Some(vec![lsp_types::Location::new(
        Test::uri(),
        Test::range(13, 14),
      )]),
    )
    .run();
}

#[test]
fn injection_completion() {
  let mut language = r"
    grammar foo;
    token bar = /<[^>]*>/ @inject(baz);
    Qux = bar;
  "
  .parse::<Language>()
  .unwrap();

  language.embed(
    "baz",
    NAMES
      .replace("Items = (Def | Use)*", "Items = '<' (Def | Use)* '>'")
      .parse::<Language>()
      .unwrap(),
  );

  Test::language(language, ())
    .initialize()
    .open("<def a use a>")
    .diagnostics(Some(1), Vec::new())
    .request::<request::Completion>(
      lsp_types::CompletionParams {
        context: None,
        partial_result_params: lsp_types::PartialResultParams::default(),
        text_document_position: Test::position(11),
        work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
      },
      Some(lsp_types::CompletionResponse::Array(vec![
        lsp_types::CompletionItem {
          detail: Some("bar".into()),
          label: "a".into(),
          ..lsp_types::CompletionItem::default()
        },
      ])),
    )
    .run();
}

#[test]
fn injection_completion_exports() {
  #[track_caller]
  fn case(text: &str, character: u32) {
    let mut language = r"
      grammar foo;
      token bar = /<[^>]*>/ @inject(baz);
      trivia space = / /;
      Qux = bar*;
    "
    .parse::<Language>()
    .unwrap();

    language.embed(
      "baz",
      NAMES
        .replace("hoisted", "hoisted @export")
        .replace("Items = (Def | Use)*", "Items = '<' (Def | Use)* '>'")
        .parse::<Language>()
        .unwrap(),
    );

    Test::language(language, ())
      .initialize()
      .open(text)
      .diagnostics(Some(1), Vec::new())
      .request::<request::Completion>(
        lsp_types::CompletionParams {
          context: None,
          partial_result_params: lsp_types::PartialResultParams::default(),
          text_document_position: Test::position(character),
          work_done_progress_params: lsp_types::WorkDoneProgressParams::default(
          ),
        },
        Some(lsp_types::CompletionResponse::Array(vec![
          lsp_types::CompletionItem {
            detail: Some("bar".into()),
            label: "a".into(),
            ..lsp_types::CompletionItem::default()
          },
        ])),
      )
      .run();
  }

  case("<use a> <def a>", 5);
  case("<def a use a> <def a>", 11);
}

#[test]
fn injection_navigation() {
  let mut language = r"
    grammar foo;
    token bar = /<[^>]*>/ @inject(baz);
    Qux = bar;
  "
  .parse::<Language>()
  .unwrap();

  language.embed(
    "baz",
    NAMES
      .replace("hoisted", "hoisted @builtin(b)")
      .replace("Items = (Def | Use)*", "Items = '<' (Def | Use)* '>'")
      .parse::<Language>()
      .unwrap(),
  );

  let hover = |character, value: &str, start, end| {
    (
      lsp_types::HoverParams {
        text_document_position_params: Test::position(character),
        work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
      },
      Some(lsp_types::Hover {
        contents: lsp_types::HoverContents::Markup(lsp_types::MarkupContent {
          kind: lsp_types::MarkupKind::PlainText,
          value: value.into(),
        }),
        range: Some(Test::range(start, end)),
      }),
    )
  };

  let (a, a_hover) = hover(11, "bar a", 11, 12);

  let (b, b_hover) = hover(17, "bar b", 17, 18);

  Test::language(language, ())
    .initialize()
    .open("<def a use a use b>")
    .diagnostics(Some(1), Vec::new())
    .request::<request::HoverRequest>(a, a_hover)
    .request::<request::HoverRequest>(b, b_hover)
    .request::<request::GotoDefinition>(
      lsp_types::GotoDefinitionParams {
        partial_result_params: lsp_types::PartialResultParams::default(),
        text_document_position_params: Test::position(11),
        work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
      },
      Some(lsp_types::GotoDefinitionResponse::Scalar(
        lsp_types::Location::new(Test::uri(), Test::range(5, 6)),
      )),
    )
    .request::<request::References>(
      lsp_types::ReferenceParams {
        context: lsp_types::ReferenceContext {
          include_declaration: true,
        },
        partial_result_params: lsp_types::PartialResultParams::default(),
        text_document_position: Test::position(11),
        work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
      },
      Some(vec![
        lsp_types::Location::new(Test::uri(), Test::range(5, 6)),
        lsp_types::Location::new(Test::uri(), Test::range(11, 12)),
      ]),
    )
    .run();
}

#[test]
fn diagnostics_sorted() {
  Test::new(NAMES)
    .initialize()
    .open("use a def")
    .diagnostics(
      Some(1),
      vec![
        lsp_types::Diagnostic {
          code: Some(lsp_types::NumberOrString::String(
            "undefined_name".into(),
          )),
          message: "undefined bar `a`".into(),
          range: Test::range(4, 5),
          severity: Some(lsp_types::DiagnosticSeverity::ERROR),
          source: Some("langue".into()),
          ..lsp_types::Diagnostic::default()
        },
        lsp_types::Diagnostic {
          message: "expected `name`, found end of file".into(),
          range: Test::range(9, 9),
          severity: Some(lsp_types::DiagnosticSeverity::ERROR),
          source: Some("langue".into()),
          ..lsp_types::Diagnostic::default()
        },
      ],
    )
    .run();
}

#[test]
fn exports() {
  let bar = "file:///bar".parse::<lsp_types::Url>().unwrap();

  Test::new(&NAMES.replace("hoisted", "hoisted @export"))
    .initialize()
    .open("def a")
    .diagnostics(Some(1), Vec::new())
    .open_at(bar.clone(), "use a")
    .diagnostics_at(bar.clone(), Some(1), Vec::new())
    .change(2, Test::range(4, 5), "b")
    .diagnostics(Some(2), Vec::new())
    .diagnostics_at(
      bar,
      Some(1),
      vec![lsp_types::Diagnostic {
        code: Some(lsp_types::NumberOrString::String("undefined_name".into())),
        message: "undefined bar `a`".into(),
        range: Test::range(4, 5),
        severity: Some(lsp_types::DiagnosticSeverity::ERROR),
        source: Some("langue".into()),
        ..lsp_types::Diagnostic::default()
      }],
    )
    .run();
}

#[test]
fn exports_imports() {
  let bar = "file:///bar".parse::<lsp_types::Url>().unwrap();

  let baz = "file:///baz".parse::<lsp_types::Url>().unwrap();

  Test::new(
    &NAMES
      .replace("hoisted", "hoisted @export")
      .replace("(Def | Use)*", "(Def | Import | Use)*")
      .replace("Use =", "Import = 'import' name @import; Use ="),
  )
  .initialize()
  .open("def a")
  .diagnostics(Some(1), Vec::new())
  .open_at(bar.clone(), "use a")
  .diagnostics_at(
    bar,
    Some(1),
    vec![lsp_types::Diagnostic {
      code: Some(lsp_types::NumberOrString::String("undefined_name".into())),
      message: "undefined bar `a`".into(),
      range: Test::range(4, 5),
      severity: Some(lsp_types::DiagnosticSeverity::ERROR),
      source: Some("langue".into()),
      ..lsp_types::Diagnostic::default()
    }],
  )
  .open_at(baz.clone(), "import foo use a")
  .diagnostics_at(baz, Some(1), Vec::new())
  .run();
}

#[test]
fn document_link() {
  Test::new(
    &NAMES
      .replace("(Def | Use)*", "(Import | Use)*")
      .replace("Use =", "Import = 'import' name @import; Use ="),
  )
  .initialize()
  .open("import bar")
  .diagnostics(
    Some(1),
    vec![lsp_types::Diagnostic {
      code: Some(lsp_types::NumberOrString::String(
        "unresolved_import".into(),
      )),
      message: "unresolved import bar".into(),
      range: Test::range(7, 10),
      severity: Some(lsp_types::DiagnosticSeverity::ERROR),
      source: Some("langue".into()),
      ..lsp_types::Diagnostic::default()
    }],
  )
  .request::<request::DocumentLinkRequest>(
    lsp_types::DocumentLinkParams {
      partial_result_params: lsp_types::PartialResultParams::default(),
      text_document: lsp_types::TextDocumentIdentifier::new(Test::uri()),
      work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
    },
    Some(vec![lsp_types::DocumentLink {
      data: None,
      range: Test::range(7, 10),
      target: Some("file:///bar".parse().unwrap()),
      tooltip: None,
    }]),
  )
  .run();
}

#[test]
fn ambiguous_related_information() {
  let a = Test::uri();
  let b = "file:///b".parse::<lsp_types::Url>().unwrap();
  let c = "file:///c".parse::<lsp_types::Url>().unwrap();

  let related = |uri: &lsp_types::Url, start: u32| {
    lsp_types::DiagnosticRelatedInformation {
      location: lsp_types::Location::new(
        uri.clone(),
        Test::range(start, start + 1),
      ),
      message: "exported here".into(),
    }
  };

  let ambiguous = |start: u32| lsp_types::Diagnostic {
    code: Some(lsp_types::NumberOrString::String("ambiguous_name".into())),
    message: "ambiguous bar `a`".into(),
    range: Test::range(24, 25),
    related_information: Some(vec![related(&b, 4), related(&a, start)]),
    severity: Some(lsp_types::DiagnosticSeverity::WARNING),
    source: Some("langue".into()),
    ..lsp_types::Diagnostic::default()
  };

  Test::new(
    &NAMES
      .replace("hoisted", "hoisted @export")
      .replace("(Def | Use)*", "(Import | Def | Use)*")
      .replace("Use =", "Import = 'import' name @import; Use ="),
  )
  .initialize()
  .open_at(a.clone(), "def a")
  .diagnostics_at(a.clone(), Some(1), Vec::new())
  .open_at(b.clone(), "def a")
  .diagnostics_at(b.clone(), Some(1), Vec::new())
  .open_at(c.clone(), "import foo import b use a")
  .diagnostics_at(c.clone(), Some(1), vec![ambiguous(4)])
  .change(2, Test::range(0, 0), " ")
  .diagnostics_at(a.clone(), Some(2), Vec::new())
  .diagnostics_at(c, Some(1), vec![ambiguous(5)])
  .run();
}

#[test]
fn will_rename_capability() {
  assert_eq!(
    Server::capabilities(&PATHS.parse::<Language>().unwrap()).workspace,
    Some(lsp_types::WorkspaceServerCapabilities {
      file_operations: Some(
        lsp_types::WorkspaceFileOperationsServerCapabilities {
          will_rename: Some(lsp_types::FileOperationRegistrationOptions {
            filters: vec![lsp_types::FileOperationFilter {
              pattern: lsp_types::FileOperationPattern {
                glob: "**/*".into(),
                matches: None,
                options: None,
              },
              scheme: Some("file".into()),
            }],
          }),
          ..lsp_types::WorkspaceFileOperationsServerCapabilities::default()
        },
      ),
      workspace_folders: None,
    }),
  );
}

#[test]
fn will_rename_files() {
  let a = "file:///x/a".parse::<lsp_types::Url>().unwrap();

  let rename = |old: &str, new: &str| lsp_types::RenameFilesParams {
    files: vec![lsp_types::FileRename {
      new_uri: new.into(),
      old_uri: old.into(),
    }],
  };

  let edit = |path: &str| {
    Some(lsp_types::WorkspaceEdit::new(HashMap::from([(
      Test::uri(),
      vec![lsp_types::TextEdit::new(Test::range(8, 11), path.into())],
    )])))
  };

  Test::new(PATHS)
    .initialize()
    .open_at(a.clone(), "def a")
    .diagnostics_at(a, Some(1), Vec::new())
    .open("import \"x/a\" use a")
    .diagnostics(Some(1), Vec::new())
    .request::<request::WillRenameFiles>(
      rename("file:///x/a", "file:///z"),
      edit("z"),
    )
    .request::<request::WillRenameFiles>(
      rename(Test::uri().as_str(), "file:///y/foo"),
      edit("../x/a"),
    )
    .request::<request::WillRenameFiles>(
      rename("file:///x", "file:///w"),
      edit("w/a"),
    )
    .run();
}

#[test]
fn imports_outside_folders() {
  let dir = tempfile::tempdir().unwrap();

  fs::write(dir.path().join("foo.baz"), "def a").unwrap();

  Test::new(PATHS)
    .initialize()
    .open_at(
      lsp_types::Url::from_file_path(dir.path().join("bar.baz")).unwrap(),
      "import \"foo.baz\" use a",
    )
    .diagnostics_at(
      lsp_types::Url::from_file_path(dir.path().join("bar.baz")).unwrap(),
      Some(1),
      Vec::new(),
    )
    .run();
}

#[test]
fn exports_extension() {
  let dir = tempfile::tempdir().unwrap();

  fs::write(dir.path().join("foo.qux"), "def a").unwrap();

  let bar = lsp_types::Url::from_file_path(dir.path().join("bar.baz")).unwrap();

  Test::new(&NAMES.replace("hoisted", "hoisted @export"))
    .initialize_with(lsp_types::InitializeParams {
      workspace_folders: Some(vec![lsp_types::WorkspaceFolder {
        name: "foo".into(),
        uri: lsp_types::Url::from_file_path(dir.path()).unwrap(),
      }]),
      ..lsp_types::InitializeParams::default()
    })
    .open_at(bar.clone(), "use a")
    .diagnostics_at(
      bar,
      Some(1),
      vec![lsp_types::Diagnostic {
        code: Some(lsp_types::NumberOrString::String("undefined_name".into())),
        message: "undefined bar `a`".into(),
        range: Test::range(4, 5),
        severity: Some(lsp_types::DiagnosticSeverity::ERROR),
        source: Some("langue".into()),
        ..lsp_types::Diagnostic::default()
      }],
    )
    .run();
}

#[test]
fn exports_encoded() {
  let dir = tempfile::tempdir().unwrap();

  fs::create_dir(dir.path().join("@foo")).unwrap();

  fs::write(dir.path().join("@foo/bar.baz"), "def a").unwrap();

  let folder = lsp_types::Url::from_file_path(dir.path()).unwrap();

  let bar = format!("{folder}/%40foo/bar.baz")
    .parse::<lsp_types::Url>()
    .unwrap();

  let baz = lsp_types::Url::from_file_path(dir.path().join("baz.baz")).unwrap();

  Test::new(&NAMES.replace("hoisted", "hoisted @export"))
    .initialize_with(lsp_types::InitializeParams {
      workspace_folders: Some(vec![lsp_types::WorkspaceFolder {
        name: "foo".into(),
        uri: folder,
      }]),
      ..lsp_types::InitializeParams::default()
    })
    .open_at(baz.clone(), "use a")
    .diagnostics_at(baz.clone(), Some(1), Vec::new())
    .open_at(bar, "def b")
    .diagnostics_at(
      lsp_types::Url::from_file_path(dir.path().join("@foo/bar.baz")).unwrap(),
      Some(1),
      Vec::new(),
    )
    .diagnostics_at(
      baz,
      Some(1),
      vec![lsp_types::Diagnostic {
        code: Some(lsp_types::NumberOrString::String("undefined_name".into())),
        message: "undefined bar `a`".into(),
        range: Test::range(4, 5),
        severity: Some(lsp_types::DiagnosticSeverity::ERROR),
        source: Some("langue".into()),
        ..lsp_types::Diagnostic::default()
      }],
    )
    .run();
}

#[test]
fn exports_ignored() {
  let dir = tempfile::tempdir().unwrap();

  fs::create_dir(dir.path().join(".foo")).unwrap();

  fs::write(dir.path().join(".foo/bar.baz"), "def a").unwrap();

  let bar =
    lsp_types::Url::from_file_path(dir.path().join(".foo/bar.baz")).unwrap();

  let baz = lsp_types::Url::from_file_path(dir.path().join("baz.baz")).unwrap();

  let undefined = vec![lsp_types::Diagnostic {
    code: Some(lsp_types::NumberOrString::String("undefined_name".into())),
    message: "undefined bar `a`".into(),
    range: Test::range(4, 5),
    severity: Some(lsp_types::DiagnosticSeverity::ERROR),
    source: Some("langue".into()),
    ..lsp_types::Diagnostic::default()
  }];

  Test::new(&NAMES.replace("hoisted", "hoisted @export"))
    .initialize_with(lsp_types::InitializeParams {
      workspace_folders: Some(vec![lsp_types::WorkspaceFolder {
        name: "foo".into(),
        uri: lsp_types::Url::from_file_path(dir.path()).unwrap(),
      }]),
      ..lsp_types::InitializeParams::default()
    })
    .open_at(baz.clone(), "use a")
    .diagnostics_at(baz.clone(), Some(1), undefined.clone())
    .watch(bar, lsp_types::FileChangeType::CHANGED, || {})
    .diagnostics_at(baz, Some(1), undefined)
    .run();
}

#[test]
fn exports_navigation() {
  let bar = "file:///bar".parse::<lsp_types::Url>().unwrap();

  let position = lsp_types::TextDocumentPositionParams {
    position: lsp_types::Position::new(0, 4),
    text_document: lsp_types::TextDocumentIdentifier::new(bar.clone()),
  };

  Test::new(&NAMES.replace("hoisted", "hoisted @export"))
    .initialize()
    .open("def a")
    .diagnostics(Some(1), Vec::new())
    .open_at(bar.clone(), "use a")
    .diagnostics_at(bar.clone(), Some(1), Vec::new())
    .request::<request::GotoDefinition>(
      lsp_types::GotoDefinitionParams {
        partial_result_params: lsp_types::PartialResultParams::default(),
        text_document_position_params: position.clone(),
        work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
      },
      Some(lsp_types::GotoDefinitionResponse::Scalar(
        lsp_types::Location::new(Test::uri(), Test::range(4, 5)),
      )),
    )
    .request::<request::HoverRequest>(
      lsp_types::HoverParams {
        text_document_position_params: position,
        work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
      },
      Some(lsp_types::Hover {
        contents: lsp_types::HoverContents::Markup(lsp_types::MarkupContent {
          kind: lsp_types::MarkupKind::PlainText,
          value: "bar a".into(),
        }),
        range: Some(Test::range(4, 5)),
      }),
    )
    .request::<request::SemanticTokensFullRequest>(
      lsp_types::SemanticTokensParams {
        partial_result_params: lsp_types::PartialResultParams::default(),
        text_document: lsp_types::TextDocumentIdentifier::new(bar),
        work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
      },
      Some(lsp_types::SemanticTokensResult::Tokens(
        lsp_types::SemanticTokens {
          data: vec![
            lsp_types::SemanticToken {
              delta_line: 0,
              delta_start: 0,
              length: 3,
              token_modifiers_bitset: 0,
              token_type: 1,
            },
            lsp_types::SemanticToken {
              delta_line: 0,
              delta_start: 4,
              length: 1,
              token_modifiers_bitset: 0,
              token_type: 0,
            },
          ],
          result_id: Some("1".into()),
        },
      )),
    )
    .run();
}

#[test]
fn exports_outside_folders() {
  let dir = tempfile::tempdir().unwrap();

  fs::create_dir(dir.path().join("foo")).unwrap();

  fs::write(dir.path().join("bar.baz"), "def a").unwrap();

  let bar = lsp_types::Url::from_file_path(dir.path().join("bar.baz")).unwrap();

  let baz =
    lsp_types::Url::from_file_path(dir.path().join("foo/baz.baz")).unwrap();

  Test::new(&NAMES.replace("hoisted", "hoisted @export"))
    .initialize_with(lsp_types::InitializeParams {
      workspace_folders: Some(vec![lsp_types::WorkspaceFolder {
        name: "foo".into(),
        uri: lsp_types::Url::from_file_path(dir.path().join("foo")).unwrap(),
      }]),
      ..lsp_types::InitializeParams::default()
    })
    .open_at(bar.clone(), "def a")
    .diagnostics_at(bar.clone(), Some(1), Vec::new())
    .open_at(baz.clone(), "use a")
    .diagnostics_at(baz.clone(), Some(1), Vec::new())
    .close_at(bar.clone())
    .diagnostics_at(bar, None, Vec::new())
    .diagnostics_at(
      baz,
      Some(1),
      vec![lsp_types::Diagnostic {
        code: Some(lsp_types::NumberOrString::String("undefined_name".into())),
        message: "undefined bar `a`".into(),
        range: Test::range(4, 5),
        severity: Some(lsp_types::DiagnosticSeverity::ERROR),
        source: Some("langue".into()),
        ..lsp_types::Diagnostic::default()
      }],
    )
    .run();
}

#[test]
fn exports_references() {
  let bar = "file:///bar".parse::<lsp_types::Url>().unwrap();

  let position = lsp_types::TextDocumentPositionParams {
    position: lsp_types::Position::new(0, 4),
    text_document: lsp_types::TextDocumentIdentifier::new(bar.clone()),
  };

  Test::new(&NAMES.replace("hoisted", "hoisted @export"))
    .initialize()
    .open("def a use a")
    .diagnostics(Some(1), Vec::new())
    .open_at(bar.clone(), "use a")
    .diagnostics_at(bar.clone(), Some(1), Vec::new())
    .request::<request::References>(
      lsp_types::ReferenceParams {
        context: lsp_types::ReferenceContext {
          include_declaration: true,
        },
        partial_result_params: lsp_types::PartialResultParams::default(),
        text_document_position: position.clone(),
        work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
      },
      Some(vec![
        lsp_types::Location::new(Test::uri(), Test::range(4, 5)),
        lsp_types::Location::new(bar.clone(), Test::range(4, 5)),
        lsp_types::Location::new(Test::uri(), Test::range(10, 11)),
      ]),
    )
    .request::<request::PrepareRenameRequest>(
      position.clone(),
      Some(lsp_types::PrepareRenameResponse::Range(Test::range(4, 5))),
    )
    .request::<request::Rename>(
      lsp_types::RenameParams {
        new_name: "b".into(),
        text_document_position: position,
        work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
      },
      Some(lsp_types::WorkspaceEdit::new(HashMap::from([
        (
          Test::uri(),
          vec![
            lsp_types::TextEdit::new(Test::range(4, 5), "b".into()),
            lsp_types::TextEdit::new(Test::range(10, 11), "b".into()),
          ],
        ),
        (
          bar,
          vec![lsp_types::TextEdit::new(Test::range(4, 5), "b".into())],
        ),
      ]))),
    )
    .run();
}

#[test]
fn exports_reopen() {
  let dir = tempfile::tempdir().unwrap();

  fs::write(dir.path().join("foo.baz"), "def a").unwrap();

  let foo = lsp_types::Url::from_file_path(dir.path().join("foo.baz")).unwrap();

  let bar = lsp_types::Url::from_file_path(dir.path().join("bar.baz")).unwrap();

  Test::new(&NAMES.replace("hoisted", "hoisted @export"))
    .initialize_with(lsp_types::InitializeParams {
      workspace_folders: Some(vec![lsp_types::WorkspaceFolder {
        name: "foo".into(),
        uri: lsp_types::Url::from_file_path(dir.path()).unwrap(),
      }]),
      ..lsp_types::InitializeParams::default()
    })
    .open_at(bar.clone(), "use a")
    .diagnostics_at(bar.clone(), Some(1), Vec::new())
    .open_at(foo.clone(), "")
    .diagnostics_at(foo.clone(), Some(1), Vec::new())
    .diagnostics_at(
      bar.clone(),
      Some(1),
      vec![lsp_types::Diagnostic {
        code: Some(lsp_types::NumberOrString::String("undefined_name".into())),
        message: "undefined bar `a`".into(),
        range: Test::range(4, 5),
        severity: Some(lsp_types::DiagnosticSeverity::ERROR),
        source: Some("langue".into()),
        ..lsp_types::Diagnostic::default()
      }],
    )
    .close_at(foo.clone())
    .diagnostics_at(foo, None, Vec::new())
    .diagnostics_at(bar, Some(1), Vec::new())
    .run();
}

#[test]
fn exports_root_uri() {
  let dir = tempfile::tempdir().unwrap();

  fs::write(dir.path().join("foo.baz"), "def a").unwrap();

  let bar = lsp_types::Url::from_file_path(dir.path().join("bar.baz")).unwrap();

  let params = lsp_types::InitializeParams {
    root_uri: Some(lsp_types::Url::from_file_path(dir.path()).unwrap()),
    ..lsp_types::InitializeParams::default()
  };

  Test::new(&NAMES.replace("hoisted", "hoisted @export"))
    .initialize_with(params)
    .open_at(bar.clone(), "use a")
    .diagnostics_at(bar, Some(1), Vec::new())
    .run();
}

#[test]
fn exports_scan() {
  let dir = tempfile::tempdir().unwrap();

  fs::write(dir.path().join("foo.baz"), "def a").unwrap();

  let foo = lsp_types::Url::from_file_path(dir.path().join("foo.baz")).unwrap();

  let bar = lsp_types::Url::from_file_path(dir.path().join("bar.baz")).unwrap();

  Test::new(&NAMES.replace("hoisted", "hoisted @export"))
    .initialize_with(lsp_types::InitializeParams {
      workspace_folders: Some(vec![lsp_types::WorkspaceFolder {
        name: "foo".into(),
        uri: lsp_types::Url::from_file_path(dir.path()).unwrap(),
      }]),
      ..lsp_types::InitializeParams::default()
    })
    .open_at(bar.clone(), "use a")
    .diagnostics_at(bar.clone(), Some(1), Vec::new())
    .open_at(foo.clone(), "def b")
    .diagnostics_at(foo.clone(), Some(1), Vec::new())
    .diagnostics_at(
      bar.clone(),
      Some(1),
      vec![lsp_types::Diagnostic {
        code: Some(lsp_types::NumberOrString::String("undefined_name".into())),
        message: "undefined bar `a`".into(),
        range: Test::range(4, 5),
        severity: Some(lsp_types::DiagnosticSeverity::ERROR),
        source: Some("langue".into()),
        ..lsp_types::Diagnostic::default()
      }],
    )
    .close_at(foo.clone())
    .diagnostics_at(foo, None, Vec::new())
    .diagnostics_at(bar, Some(1), Vec::new())
    .run();
}

#[test]
fn exports_watch() {
  let dir = tempfile::tempdir().unwrap();

  let path = dir.path().join("foo.baz");

  fs::write(&path, "def a").unwrap();

  let foo = lsp_types::Url::from_file_path(&path).unwrap();

  let bar = lsp_types::Url::from_file_path(dir.path().join("bar.baz")).unwrap();

  let removed = path.clone();

  Test::new(&NAMES.replace("hoisted", "hoisted @export"))
    .initialize_with(lsp_types::InitializeParams {
      capabilities: lsp_types::ClientCapabilities {
        workspace: Some(lsp_types::WorkspaceClientCapabilities {
          did_change_watched_files: Some(
            lsp_types::DidChangeWatchedFilesClientCapabilities {
              dynamic_registration: Some(true),
              relative_pattern_support: None,
            },
          ),
          ..lsp_types::WorkspaceClientCapabilities::default()
        }),
        ..lsp_types::ClientCapabilities::default()
      },
      workspace_folders: Some(vec![lsp_types::WorkspaceFolder {
        name: "foo".into(),
        uri: lsp_types::Url::from_file_path(dir.path()).unwrap(),
      }]),
      ..lsp_types::InitializeParams::default()
    })
    .initialized()
    .registration(
      0,
      lsp_types::RegistrationParams {
        registrations: vec![lsp_types::Registration {
          id: "watched-files".into(),
          method: "workspace/didChangeWatchedFiles".into(),
          register_options: Some(
            serde_json::to_value(
              lsp_types::DidChangeWatchedFilesRegistrationOptions {
                watchers: vec![lsp_types::FileSystemWatcher {
                  glob_pattern: lsp_types::GlobPattern::String("**/*".into()),
                  kind: None,
                }],
              },
            )
            .unwrap(),
          ),
        }],
      },
    )
    .open_at(bar.clone(), "use a")
    .diagnostics_at(bar.clone(), Some(1), Vec::new())
    .watch(foo.clone(), lsp_types::FileChangeType::DELETED, move || {
      fs::remove_file(removed).unwrap();
    })
    .diagnostics_at(
      bar.clone(),
      Some(1),
      vec![lsp_types::Diagnostic {
        code: Some(lsp_types::NumberOrString::String("undefined_name".into())),
        message: "undefined bar `a`".into(),
        range: Test::range(4, 5),
        severity: Some(lsp_types::DiagnosticSeverity::ERROR),
        source: Some("langue".into()),
        ..lsp_types::Diagnostic::default()
      }],
    )
    .watch(foo, lsp_types::FileChangeType::CREATED, move || {
      fs::write(path, "def a").unwrap();
    })
    .diagnostics_at(bar, Some(1), Vec::new())
    .run();
}

#[test]
fn folding_range() {
  Test::new(
    r"
    grammar foo;
    token bar = /[a-z]+/;
    trivia space = /\s+/;
    Baz = Qux*;
    Qux = '{' bar* '}';
  ",
  )
  .initialize()
  .open("{ a }\n{\nb\n}")
  .diagnostics(Some(1), Vec::new())
  .request::<request::FoldingRangeRequest>(
    lsp_types::FoldingRangeParams {
      partial_result_params: lsp_types::PartialResultParams::default(),
      text_document: lsp_types::TextDocumentIdentifier::new(Test::uri()),
      work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
    },
    Some(vec![lsp_types::FoldingRange {
      end_line: 3,
      start_line: 1,
      ..lsp_types::FoldingRange::default()
    }]),
  )
  .run();
}

#[test]
fn folding_range_comments() {
  Test::new(TOKENS)
    .initialize()
    .open("# a\n# b\n\n# c\nlet a = 1")
    .diagnostics(Some(1), Vec::new())
    .request::<request::FoldingRangeRequest>(
      lsp_types::FoldingRangeParams {
        partial_result_params: lsp_types::PartialResultParams::default(),
        text_document: lsp_types::TextDocumentIdentifier::new(Test::uri()),
        work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
      },
      Some(vec![lsp_types::FoldingRange {
        end_line: 1,
        kind: Some(lsp_types::FoldingRangeKind::Comment),
        start_line: 0,
        ..lsp_types::FoldingRange::default()
      }]),
    )
    .run();
}

#[test]
fn formatting() {
  Test::new(NAMES)
    .initialize()
    .open("def  a")
    .diagnostics(Some(1), Vec::new())
    .request::<request::Formatting>(
      lsp_types::DocumentFormattingParams {
        options: lsp_types::FormattingOptions::default(),
        text_document: lsp_types::TextDocumentIdentifier::new(Test::uri()),
        work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
      },
      Some(vec![lsp_types::TextEdit {
        new_text: "def a".into(),
        range: Test::range(0, 6),
      }]),
    )
    .run();
}

#[test]
fn range_formatting() {
  Test::new(NAMES)
    .initialize()
    .open("def  a\ndef  b")
    .diagnostics(Some(1), Vec::new())
    .request::<request::RangeFormatting>(
      lsp_types::DocumentRangeFormattingParams {
        options: lsp_types::FormattingOptions::default(),
        range: lsp_types::Range::new(
          lsp_types::Position::new(1, 0),
          lsp_types::Position::new(1, 6),
        ),
        text_document: lsp_types::TextDocumentIdentifier::new(Test::uri()),
        work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
      },
      Some(vec![lsp_types::TextEdit {
        new_text: " ".into(),
        range: lsp_types::Range::new(
          lsp_types::Position::new(1, 3),
          lsp_types::Position::new(1, 5),
        ),
      }]),
    )
    .run();
}

#[test]
fn hooks() {
  struct Foo;

  impl Hooks for Foo {
    fn hover(&self, token: &SyntaxToken) -> Option<String> {
      Some(token.text().into())
    }

    fn validate(
      &self,
      semantics: &Semantics,
      diagnostics: &mut Vec<Diagnostic>,
    ) {
      diagnostics.push(Diagnostic::warning(semantics.root().to_string(), 0..1));
    }
  }

  Test::hooks(NAMES, Foo)
    .initialize()
    .open("def a")
    .diagnostics(
      Some(1),
      vec![lsp_types::Diagnostic {
        message: "def a".into(),
        range: Test::range(0, 1),
        severity: Some(lsp_types::DiagnosticSeverity::WARNING),
        source: Some("langue".into()),
        ..lsp_types::Diagnostic::default()
      }],
    )
    .request::<request::HoverRequest>(
      lsp_types::HoverParams {
        text_document_position_params: Test::position(4),
        work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
      },
      Some(lsp_types::Hover {
        contents: lsp_types::HoverContents::Markup(lsp_types::MarkupContent {
          kind: lsp_types::MarkupKind::PlainText,
          value: "a".into(),
        }),
        range: Some(Test::range(4, 5)),
      }),
    )
    .run();
}

#[test]
fn hooks_injection() {
  struct Foo(Bar);

  impl Hooks for Foo {
    fn embedded(&self, language: &str) -> Option<&dyn Hooks> {
      (language == "baz").then_some(&self.0 as &dyn Hooks)
    }
  }

  struct Bar;

  impl Hooks for Bar {
    fn hover(&self, token: &SyntaxToken) -> Option<String> {
      Some(token.text().into())
    }

    fn validate(
      &self,
      semantics: &Semantics,
      diagnostics: &mut Vec<Diagnostic>,
    ) {
      diagnostics.push(Diagnostic::warning(semantics.root().to_string(), 0..1));
    }
  }

  let mut language = r"
    grammar foo;
    token bar = /<[^>]*>/ @inject(baz);
    trivia space = / /;
    Qux = bar;
  "
  .parse::<Language>()
  .unwrap();

  language.embed(
    "baz",
    NAMES
      .replace("Items = (Def | Use)*", "Items = '<' (Def | Use)* '>'")
      .parse::<Language>()
      .unwrap(),
  );

  Test::language(language, Foo(Bar))
    .initialize()
    .open(" <def a>")
    .diagnostics(
      Some(1),
      vec![lsp_types::Diagnostic {
        message: "<def a>".into(),
        range: Test::range(1, 2),
        severity: Some(lsp_types::DiagnosticSeverity::WARNING),
        source: Some("langue".into()),
        ..lsp_types::Diagnostic::default()
      }],
    )
    .request::<request::HoverRequest>(
      lsp_types::HoverParams {
        text_document_position_params: Test::position(6),
        work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
      },
      Some(lsp_types::Hover {
        contents: lsp_types::HoverContents::Markup(lsp_types::MarkupContent {
          kind: lsp_types::MarkupKind::PlainText,
          value: "a".into(),
        }),
        range: Some(Test::range(6, 7)),
      }),
    )
    .run();
}

#[test]
fn handler_panic() {
  struct Foo;

  impl Hooks for Foo {
    fn hover(&self, _token: &SyntaxToken) -> Option<String> {
      panic!("foo")
    }
  }

  Test::hooks(NAMES, Foo)
    .initialize()
    .open("def a")
    .diagnostics(Some(1), Vec::new())
    .respond::<request::HoverRequest>(
      lsp_types::HoverParams {
        text_document_position_params: Test::position(1),
        work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
      },
      Err(lsp_server::ResponseError {
        code: lsp_server::ErrorCode::InternalError as i32,
        data: None,
        message: "request handler panicked".into(),
      }),
    )
    .run();
}

#[test]
fn lifecycle() {
  let (sender, receiver) = crossbeam_channel::unbounded();

  let (client, messages) = crossbeam_channel::unbounded();

  for message in [
    json!({"id": 0, "method": "textDocument/hover", "params": {}}),
    json!({
      "method": "textDocument/didOpen",
      "params": {
        "textDocument": {
          "uri": "file:///foo",
          "languageId": "foo",
          "version": 1,
          "text": "bar",
        },
      },
    }),
    json!({"id": 1, "method": "initialize", "params": {"capabilities": {}}}),
    json!({"id": 2, "method": "initialize", "params": {"capabilities": {}}}),
    json!({"id": 3, "method": "foo"}),
    json!({"id": 4, "method": "textDocument/hover", "params": {}}),
    json!({"id": 5, "method": "shutdown"}),
    json!({"id": 6, "method": "shutdown"}),
    json!({"method": "exit"}),
    json!({"id": 7, "method": "shutdown"}),
  ] {
    sender
      .send(serde_json::from_value::<lsp_server::Message>(message).unwrap())
      .unwrap();
  }

  let language = NAMES.parse::<Language>().unwrap();

  let capabilities = Server::capabilities(&language);

  Server::new(client, language, ()).serve(&receiver);

  assert_eq!(
    messages
      .try_iter()
      .map(|message| serde_json::to_value(message).unwrap())
      .collect::<Vec<Value>>(),
    vec![
      json!({"id": 0, "error": {"code": -32002, "message": "Server not initialized"}}),
      json!({
        "id": 1,
        "result": {
          "capabilities": capabilities,
          "serverInfo": {
            "name": "langue",
            "version": env!("CARGO_PKG_VERSION"),
          },
        },
      }),
      json!({"id": 2, "error": {"code": -32600, "message": "Invalid request"}}),
      json!({"id": 3, "error": {"code": -32601, "message": "Method not found"}}),
      json!({
        "id": 4,
        "error": {"code": -32602, "message": "missing field `textDocument`"},
      }),
      json!({"id": 5, "result": null}),
      json!({"id": 6, "error": {"code": -32600, "message": "Invalid request"}}),
    ],
  );
}

#[test]
fn linked_editing_range() {
  let bar = "file:///bar".parse::<lsp_types::Url>().unwrap();

  let params = |character: u32| lsp_types::LinkedEditingRangeParams {
    text_document_position_params: Test::position(character),
    work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
  };

  Test::new(&NAMES.replace("hoisted", "hoisted @export"))
    .initialize()
    .open("def a use a def b use b")
    .diagnostics(Some(1), Vec::new())
    .open_at(bar.clone(), "use a")
    .diagnostics_at(bar, Some(1), Vec::new())
    .request::<request::LinkedEditingRange>(
      params(22),
      Some(lsp_types::LinkedEditingRanges {
        ranges: vec![Test::range(16, 17), Test::range(22, 23)],
        word_pattern: None,
      }),
    )
    .request::<request::LinkedEditingRange>(params(4), None)
    .request::<request::LinkedEditingRange>(params(0), None)
    .run();
}

#[test]
fn members() {
  Test::new(MEMBERS)
    .initialize()
    .open("mod a { let b; } let b; use a.b; use b;")
    .diagnostics(Some(1), Vec::new())
    .request::<request::GotoDefinition>(
      lsp_types::GotoDefinitionParams {
        partial_result_params: lsp_types::PartialResultParams::default(),
        text_document_position_params: Test::position(30),
        work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
      },
      Some(lsp_types::GotoDefinitionResponse::Scalar(
        lsp_types::Location::new(Test::uri(), Test::range(12, 13)),
      )),
    )
    .request::<request::References>(
      lsp_types::ReferenceParams {
        context: lsp_types::ReferenceContext {
          include_declaration: false,
        },
        partial_result_params: lsp_types::PartialResultParams::default(),
        text_document_position: Test::position(12),
        work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
      },
      Some(vec![lsp_types::Location::new(
        Test::uri(),
        Test::range(30, 31),
      )]),
    )
    .request::<request::Rename>(
      lsp_types::RenameParams {
        new_name: "c".into(),
        text_document_position: Test::position(30),
        work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
      },
      Some(lsp_types::WorkspaceEdit::new(HashMap::from([(
        Test::uri(),
        vec![
          lsp_types::TextEdit::new(Test::range(12, 13), "c".into()),
          lsp_types::TextEdit::new(Test::range(30, 31), "c".into()),
        ],
      )]))),
    )
    .run();
}

#[hegel::test]
fn model(tc: hegel::TestCase) {
  const GRAMMAR: &str = r"
    grammar foo;
    kind bar: hoisted @export;
    kind baz: sequential;
    token name = /[a-zé]+/;
    trivia space = /\s+/;
    trivia comment = /#[^\n]*/;
    Items = (Def | Import | Use | Block | Let)*;
    Def = 'def' name @def(bar);
    Import = 'import' name @import;
    Use = 'use' name @ref(bar | baz);
    Block @scope = '{' Items '}';
    Let = 'let' name @def(baz) ';';
  ";

  const PIECES: [&str; 21] = [
    "def a ",
    "def b ",
    "use a ",
    "use b ",
    "let c; ",
    "use c ",
    "{",
    "}",
    "import a ",
    "import b ",
    " ",
    "\n",
    "\r\n",
    "\r",
    "é",
    "😀",
    "x",
    ";",
    "# 😀\n",
    "\u{2028}",
    "\u{85}",
  ];

  const URIS: [&str; 2] = ["file:///a", "file:///b"];

  fn call(
    server: &mut Server,
    client: &Receiver<Outgoing>,
    published: &mut BTreeMap<lsp_types::Url, Vec<lsp_types::Diagnostic>>,
    message: lsp_server::Message,
  ) -> Option<lsp_server::Response> {
    server.handle(Event::from(message));

    settle(server);

    let messages = client
      .try_iter()
      .map(|message| {
        serde_json::from_value::<lsp_server::Message>(
          serde_json::to_value(message).unwrap(),
        )
        .unwrap()
      })
      .collect::<Vec<lsp_server::Message>>();

    for message in &messages {
      if let lsp_server::Message::Notification(notification) = message {
        let params = serde_json::from_value::<
          lsp_types::PublishDiagnosticsParams,
        >(notification.params.clone())
        .unwrap();

        published.insert(params.uri, params.diagnostics);
      }
    }

    messages.into_iter().find_map(|message| match message {
      lsp_server::Message::Response(response) => Some(response),
      _ => None,
    })
  }

  fn draw(tc: &hegel::TestCase, max: usize) -> usize {
    tc.draw(hegel::generators::integers::<usize>().max_value(max))
  }

  fn lines(text: &str) -> Vec<Range<usize>> {
    let mut lines = Vec::new();

    let mut start = 0;

    let mut chars = text.char_indices().peekable();

    while let Some((i, c)) = chars.next() {
      if c == '\r' && chars.peek().is_some_and(|&(_, c)| c == '\n') {
        chars.next();
        lines.push(start..i);
        start = i + 2;
      } else if matches!(c, '\r' | '\n') {
        lines.push(start..i);
        start = i + 1;
      }
    }

    lines.push(start..text.len());

    lines
  }

  fn offset(text: &str, position: lsp_types::Position) -> usize {
    let Some(line) = lines(text).get(position.line as usize).cloned() else {
      return text.len();
    };

    let mut units = 0;

    for (i, c) in text[line.clone()].char_indices() {
      units += c.len_utf16();

      if units > position.character as usize {
        return line.start + i;
      }
    }

    line.end
  }

  fn pieces(tc: &hegel::TestCase, max: usize) -> String {
    (0..draw(tc, max))
      .map(|_| PIECES[draw(tc, PIECES.len() - 1)])
      .collect()
  }

  fn position(tc: &hegel::TestCase, text: &str) -> lsp_types::Position {
    let lines = lines(text);

    let line = draw(tc, lines.len() + 1);

    let width = lines
      .get(line)
      .map_or(0, |line| text[line.clone()].encode_utf16().count());

    lsp_types::Position::new(
      u32::try_from(line).unwrap(),
      u32::try_from(draw(tc, width + 2)).unwrap(),
    )
  }

  let language = GRAMMAR.parse::<Language>().unwrap();

  let (sender, client) = crossbeam_channel::unbounded();

  let mut server =
    Server::new(sender, GRAMMAR.parse::<Language>().unwrap(), ());

  let mut published = BTreeMap::new();

  let mut model = BTreeMap::<lsp_types::Url, (String, i32)>::new();

  call(
    &mut server,
    &client,
    &mut published,
    lsp_server::Request::new(
      0.into(),
      "initialize".into(),
      json!({"capabilities": {}}),
    )
    .into(),
  );

  call(
    &mut server,
    &client,
    &mut published,
    lsp_server::Notification::new("initialized".into(), json!({})).into(),
  );

  for id in 1..=draw(&tc, 11) + 1 {
    let uri = URIS[draw(&tc, URIS.len() - 1)]
      .parse::<lsp_types::Url>()
      .unwrap();

    let text = model.get(&uri).map_or_default(|(text, _)| text.clone());

    let message = match draw(&tc, 5) {
      0 => {
        let text = pieces(&tc, 8);

        let message = lsp_server::Notification::new(
          "textDocument/didOpen".into(),
          json!({
            "textDocument": {
              "uri": uri,
              "languageId": "foo",
              "version": 1,
              "text": text,
            },
          }),
        );

        model.insert(uri, (text, 1));

        message.into()
      }
      1 => {
        model.remove(&uri);

        lsp_server::Notification::new(
          "textDocument/didClose".into(),
          json!({"textDocument": {"uri": uri}}),
        )
        .into()
      }
      2 | 3 => {
        let mut text = text;

        let mut changes = Vec::new();

        for _ in 0..=draw(&tc, 2) {
          let insert = pieces(&tc, 3);

          if draw(&tc, 9) == 0 {
            changes.push(json!({"text": insert}));
            text = insert;
            continue;
          }

          let a = position(&tc, &text);

          let b = position(&tc, &text);

          let (start, end) = if offset(&text, a) <= offset(&text, b) {
            (a, b)
          } else {
            (b, a)
          };

          text.replace_range(offset(&text, start)..offset(&text, end), &insert);

          changes.push(json!({
            "range": {"start": start, "end": end},
            "text": insert,
          }));
        }

        let version = model.get(&uri).map_or(0, |(_, version)| version + 1);

        let message = lsp_server::Notification::new(
          "textDocument/didChange".into(),
          json!({
            "textDocument": {"uri": uri, "version": version},
            "contentChanges": changes,
          }),
        );

        if model.contains_key(&uri) {
          model.insert(uri, (text, version));
        }

        message.into()
      }
      _ => {
        let document = json!({"uri": uri});

        let position = position(&tc, &text);

        let (method, params) = match draw(&tc, 11) {
          0 => (
            "textDocument/completion",
            json!({"textDocument": document, "position": position}),
          ),
          1 => (
            "textDocument/definition",
            json!({"textDocument": document, "position": position}),
          ),
          2 => (
            "textDocument/documentHighlight",
            json!({"textDocument": document, "position": position}),
          ),
          3 => (
            "textDocument/documentSymbol",
            json!({"textDocument": document}),
          ),
          4 => (
            "textDocument/foldingRange",
            json!({"textDocument": document}),
          ),
          5 => (
            "textDocument/formatting",
            json!({
              "textDocument": document,
              "options": {"tabSize": 2, "insertSpaces": true},
            }),
          ),
          6 => (
            "textDocument/hover",
            json!({"textDocument": document, "position": position}),
          ),
          7 => (
            "textDocument/prepareRename",
            json!({"textDocument": document, "position": position}),
          ),
          8 => (
            "textDocument/references",
            json!({
              "textDocument": document,
              "position": position,
              "context": {"includeDeclaration": true},
            }),
          ),
          9 => (
            "textDocument/rename",
            json!({
              "textDocument": document,
              "position": position,
              "newName": "foo",
            }),
          ),
          10 => (
            "textDocument/selectionRange",
            json!({"textDocument": document, "positions": [position]}),
          ),
          _ => (
            "textDocument/semanticTokens/full",
            json!({"textDocument": document}),
          ),
        };

        lsp_server::Request::new(
          i32::try_from(id).unwrap().into(),
          method.into(),
          params,
        )
        .into()
      }
    };

    let response = call(&mut server, &client, &mut published, message);

    assert!(response.is_none_or(|response| response.response_result.is_ok()));

    let workspace = &server.workspace;

    let documents = model
      .iter()
      .map(|(uri, (text, _))| (uri, Document::new(&language, text)))
      .collect::<Vec<(&lsp_types::Url, Document)>>();

    let mut project =
      Project::new(&language, |uri: &lsp_types::Url, path| uri.join(path).ok());

    for (uri, document) in &documents {
      project.insert(&language, (*uri).clone(), document.clone());
    }

    let exports = Exports::new(&project);

    for (uri, document) in &documents {
      let entry = workspace.entry(uri).unwrap();

      assert_eq!(entry.version, model[*uri].1);

      assert_eq!(entry.document.parse, document.parse);

      let diagnostics = document.diagnostics(&language, &(), uri, exports);

      assert_eq!(entry.diagnostics, diagnostics);

      assert_eq!(
        published.get(*uri),
        Some(&document.lsp_diagnostics(&diagnostics, uri, exports)),
      );

      assert_eq!(
        entry.document.semantic_tokens(
          &language,
          uri,
          workspace.exports(),
          None
        ),
        document.semantic_tokens(&language, uri, exports, None),
      );
    }

    for uri in URIS {
      let uri = uri.parse::<lsp_types::Url>().unwrap();

      if !model.contains_key(&uri) {
        assert!(workspace.entry(&uri).is_none());
        assert!(published.get(&uri).is_none_or(Vec::is_empty));
      }
    }
  }
}

#[test]
fn prepare_rename() {
  Test::new(NAMES)
    .initialize()
    .open("def a use a")
    .diagnostics(Some(1), Vec::new())
    .request::<request::PrepareRenameRequest>(
      Test::position(11),
      Some(lsp_types::PrepareRenameResponse::Range(Test::range(10, 11))),
    )
    .run();
}

#[test]
fn references() {
  Test::new(NAMES)
    .initialize()
    .open("def a use a use a")
    .diagnostics(Some(1), Vec::new())
    .request::<request::References>(
      lsp_types::ReferenceParams {
        context: lsp_types::ReferenceContext {
          include_declaration: false,
        },
        partial_result_params: lsp_types::PartialResultParams::default(),
        text_document_position: Test::position(11),
        work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
      },
      Some(vec![
        lsp_types::Location::new(Test::uri(), Test::range(10, 11)),
        lsp_types::Location::new(Test::uri(), Test::range(16, 17)),
      ]),
    )
    .run();
}

#[test]
fn rename() {
  fn params(new_name: &str) -> lsp_types::RenameParams {
    lsp_types::RenameParams {
      new_name: new_name.into(),
      text_document_position: Test::position(4),
      work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
    }
  }

  Test::new(NAMES)
    .initialize()
    .open("def a use a def c")
    .diagnostics(Some(1), Vec::new())
    .request::<request::Rename>(
      params("b"),
      Some(lsp_types::WorkspaceEdit::new(HashMap::from([(
        Test::uri(),
        vec![
          lsp_types::TextEdit::new(Test::range(4, 5), "b".into()),
          lsp_types::TextEdit::new(Test::range(10, 11), "b".into()),
        ],
      )]))),
    )
    .respond::<request::Rename>(
      params("use"),
      Err(lsp_server::ResponseError {
        code: lsp_server::ErrorCode::InvalidParams as i32,
        data: None,
        message: "`use` is not a valid `name`".into(),
      }),
    )
    .respond::<request::Rename>(
      params("c"),
      Err(lsp_server::ResponseError {
        code: lsp_server::ErrorCode::InvalidParams as i32,
        data: None,
        message: "`c` would be defined twice".into(),
      }),
    )
    .run();
}

#[test]
fn rename_conflict_with_errors() {
  Test::new(NAMES)
    .initialize()
    .open("def a def c use")
    .diagnostics(
      Some(1),
      vec![lsp_types::Diagnostic {
        message: "expected `name`, found end of file".into(),
        range: Test::range(15, 15),
        severity: Some(lsp_types::DiagnosticSeverity::ERROR),
        source: Some("langue".into()),
        ..lsp_types::Diagnostic::default()
      }],
    )
    .respond::<request::Rename>(
      lsp_types::RenameParams {
        new_name: "c".into(),
        text_document_position: Test::position(4),
        work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
      },
      Err(lsp_server::ResponseError {
        code: lsp_server::ErrorCode::InvalidParams as i32,
        data: None,
        message: "`c` would be defined twice".into(),
      }),
    )
    .run();
}

#[test]
fn selection_range() {
  Test::new(
    r"
    grammar foo;
    token bar = /[a-z]+/;
    trivia space = /\s+/;
    Baz = Qux*;
    Qux = '(' bar ')';
  ",
  )
  .initialize()
  .open("(a) (b)")
  .diagnostics(Some(1), Vec::new())
  .request::<request::SelectionRangeRequest>(
    lsp_types::SelectionRangeParams {
      partial_result_params: lsp_types::PartialResultParams::default(),
      positions: vec![lsp_types::Position::new(0, 5)],
      text_document: lsp_types::TextDocumentIdentifier::new(Test::uri()),
      work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
    },
    Some(vec![lsp_types::SelectionRange {
      parent: Some(Box::new(lsp_types::SelectionRange {
        parent: Some(Box::new(lsp_types::SelectionRange {
          parent: None,
          range: Test::range(0, 7),
        })),
        range: Test::range(4, 7),
      })),
      range: Test::range(5, 6),
    }]),
  )
  .run();
}

#[test]
fn selection_range_empty() {
  Test::new(NAMES)
    .initialize()
    .open("")
    .diagnostics(Some(1), Vec::new())
    .request::<request::SelectionRangeRequest>(
      lsp_types::SelectionRangeParams {
        partial_result_params: lsp_types::PartialResultParams::default(),
        positions: vec![lsp_types::Position::new(0, 0)],
        text_document: lsp_types::TextDocumentIdentifier::new(Test::uri()),
        work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
      },
      Some(vec![lsp_types::SelectionRange {
        parent: None,
        range: Test::range(0, 0),
      }]),
    )
    .run();
}

#[test]
fn semantic_tokens() {
  let token =
    |delta_line, delta_start, length, token_type| lsp_types::SemanticToken {
      delta_line,
      delta_start,
      length,
      token_modifiers_bitset: 0,
      token_type,
    };

  Test::new(TOKENS)
    .initialize()
    .open("let a =\n1 # b")
    .diagnostics(Some(1), Vec::new())
    .request::<request::SemanticTokensFullRequest>(
      lsp_types::SemanticTokensParams {
        partial_result_params: lsp_types::PartialResultParams::default(),
        text_document: lsp_types::TextDocumentIdentifier::new(Test::uri()),
        work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
      },
      Some(lsp_types::SemanticTokensResult::Tokens(
        lsp_types::SemanticTokens {
          data: vec![
            token(0, 0, 3, 1),
            token(0, 6, 1, 3),
            token(1, 0, 1, 2),
            token(0, 2, 3, 0),
          ],
          result_id: Some("1".into()),
        },
      )),
    )
    .run();
}

#[test]
fn semantic_tokens_injection() {
  let mut language = r"
    grammar foo;
    token bar = /<[^>]*>/ @inject(baz);
    token qux = /[0-9]+/ @highlight(number);
    trivia space = / /;
    Corge = (bar | qux)*;
  "
  .parse::<Language>()
  .unwrap();

  language.embed(
    "baz",
    r"
      grammar baz;
      token quux = /[a-z]+/ @highlight(variable);
      token garply = /[<>]/;
      Waldo = garply quux garply;
    "
    .parse::<Language>()
    .unwrap(),
  );

  let token =
    |delta_line, delta_start, length, token_type| lsp_types::SemanticToken {
      delta_line,
      delta_start,
      length,
      token_modifiers_bitset: 0,
      token_type,
    };

  Test::language(language, ())
    .initialize()
    .open("1 <a> 2")
    .diagnostics(Some(1), Vec::new())
    .request::<request::SemanticTokensFullRequest>(
      lsp_types::SemanticTokensParams {
        partial_result_params: lsp_types::PartialResultParams::default(),
        text_document: lsp_types::TextDocumentIdentifier::new(Test::uri()),
        work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
      },
      Some(lsp_types::SemanticTokensResult::Tokens(
        lsp_types::SemanticTokens {
          data: vec![token(0, 0, 1, 0), token(0, 3, 1, 1), token(0, 3, 1, 0)],
          result_id: Some("1".into()),
        },
      )),
    )
    .run();
}

#[test]
fn semantic_tokens_injection_kinds() {
  let mut language = r"
    grammar foo;
    token bar = /<[^>]*>/ @inject(baz);
    Qux = bar;
  "
  .parse::<Language>()
  .unwrap();

  language.embed(
    "baz",
    NAMES
      .replace("Items = (Def | Use)*", "Items = '<' (Def | Use)* '>'")
      .parse::<Language>()
      .unwrap(),
  );

  let token = |delta_start, length, token_type, token_modifiers_bitset| {
    lsp_types::SemanticToken {
      delta_line: 0,
      delta_start,
      length,
      token_modifiers_bitset,
      token_type,
    }
  };

  Test::language(language, ())
    .initialize()
    .open("<def a use a>")
    .diagnostics(Some(1), Vec::new())
    .request::<request::SemanticTokensFullRequest>(
      lsp_types::SemanticTokensParams {
        partial_result_params: lsp_types::PartialResultParams::default(),
        text_document: lsp_types::TextDocumentIdentifier::new(Test::uri()),
        work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
      },
      Some(lsp_types::SemanticTokensResult::Tokens(
        lsp_types::SemanticTokens {
          data: vec![
            token(0, 1, 2, 0),
            token(1, 3, 1, 0),
            token(4, 1, 0, 1),
            token(2, 3, 1, 0),
            token(4, 1, 0, 0),
            token(1, 1, 2, 0),
          ],
          result_id: Some("1".into()),
        },
      )),
    )
    .run();
}

#[test]
fn semantic_tokens_delta() {
  fn params(previous: &str) -> lsp_types::SemanticTokensDeltaParams {
    lsp_types::SemanticTokensDeltaParams {
      partial_result_params: lsp_types::PartialResultParams::default(),
      previous_result_id: previous.into(),
      text_document: lsp_types::TextDocumentIdentifier::new(Test::uri()),
      work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
    }
  }

  let token =
    |delta_line, delta_start, length, token_type| lsp_types::SemanticToken {
      delta_line,
      delta_start,
      length,
      token_modifiers_bitset: 0,
      token_type,
    };

  Test::new(TOKENS)
    .initialize()
    .open("let a =\n1 # b")
    .diagnostics(Some(1), Vec::new())
    .request::<request::SemanticTokensFullRequest>(
      lsp_types::SemanticTokensParams {
        partial_result_params: lsp_types::PartialResultParams::default(),
        text_document: lsp_types::TextDocumentIdentifier::new(Test::uri()),
        work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
      },
      Some(lsp_types::SemanticTokensResult::Tokens(
        lsp_types::SemanticTokens {
          data: vec![
            token(0, 0, 3, 1),
            token(0, 6, 1, 3),
            token(1, 0, 1, 2),
            token(0, 2, 3, 0),
          ],
          result_id: Some("1".into()),
        },
      )),
    )
    .notification::<notification::DidChangeTextDocument>(
      lsp_types::DidChangeTextDocumentParams {
        content_changes: vec![lsp_types::TextDocumentContentChangeEvent {
          range: Some(lsp_types::Range::new(
            lsp_types::Position::new(1, 0),
            lsp_types::Position::new(1, 1),
          )),
          range_length: None,
          text: "22".into(),
        }],
        text_document: lsp_types::VersionedTextDocumentIdentifier::new(
          Test::uri(),
          2,
        ),
      },
    )
    .diagnostics(Some(2), Vec::new())
    .request::<request::SemanticTokensFullDeltaRequest>(
      params("1"),
      Some(lsp_types::SemanticTokensFullDeltaResult::TokensDelta(
        lsp_types::SemanticTokensDelta {
          edits: vec![lsp_types::SemanticTokensEdit {
            data: Some(vec![token(1, 0, 2, 2), token(0, 3, 3, 0)]),
            delete_count: 10,
            start: 10,
          }],
          result_id: Some("2".into()),
        },
      )),
    )
    .request::<request::SemanticTokensFullDeltaRequest>(
      params("1"),
      Some(lsp_types::SemanticTokensFullDeltaResult::Tokens(
        lsp_types::SemanticTokens {
          data: vec![
            token(0, 0, 3, 1),
            token(0, 6, 1, 3),
            token(1, 0, 2, 2),
            token(0, 3, 3, 0),
          ],
          result_id: Some("3".into()),
        },
      )),
    )
    .run();
}

#[test]
fn semantic_tokens_multiline() {
  Test::new(
    r#"
    grammar foo;
    token bar = /"[^"]*"/ @highlight(string);
    Baz = bar;
  "#,
  )
  .initialize()
  .open("\"a\r\nb\rc\"")
  .diagnostics(Some(1), Vec::new())
  .request::<request::SemanticTokensFullRequest>(
    lsp_types::SemanticTokensParams {
      partial_result_params: lsp_types::PartialResultParams::default(),
      text_document: lsp_types::TextDocumentIdentifier::new(Test::uri()),
      work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
    },
    Some(lsp_types::SemanticTokensResult::Tokens(
      lsp_types::SemanticTokens {
        data: vec![
          lsp_types::SemanticToken {
            delta_line: 0,
            delta_start: 0,
            length: 2,
            token_modifiers_bitset: 0,
            token_type: 0,
          },
          lsp_types::SemanticToken {
            delta_line: 1,
            delta_start: 0,
            length: 1,
            token_modifiers_bitset: 0,
            token_type: 0,
          },
          lsp_types::SemanticToken {
            delta_line: 1,
            delta_start: 0,
            length: 2,
            token_modifiers_bitset: 0,
            token_type: 0,
          },
        ],
        result_id: Some("1".into()),
      },
    )),
  )
  .run();
}

#[test]
fn semantic_tokens_range() {
  Test::new(TOKENS)
    .initialize()
    .open("let a =\n1 # b")
    .diagnostics(Some(1), Vec::new())
    .request::<request::SemanticTokensRangeRequest>(
      lsp_types::SemanticTokensRangeParams {
        partial_result_params: lsp_types::PartialResultParams::default(),
        range: lsp_types::Range::new(
          lsp_types::Position::new(1, 0),
          lsp_types::Position::new(1, 1),
        ),
        text_document: lsp_types::TextDocumentIdentifier::new(Test::uri()),
        work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
      },
      Some(lsp_types::SemanticTokensRangeResult::Tokens(
        lsp_types::SemanticTokens {
          data: vec![lsp_types::SemanticToken {
            delta_line: 1,
            delta_start: 0,
            length: 1,
            token_modifiers_bitset: 0,
            token_type: 2,
          }],
          result_id: None,
        },
      )),
    )
    .run();
}

#[test]
fn semantic_tokens_names() {
  let token = |delta_start, length, token_modifiers_bitset, token_type| {
    lsp_types::SemanticToken {
      delta_line: 0,
      delta_start,
      length,
      token_modifiers_bitset,
      token_type,
    }
  };

  Test::new(NAMES)
    .initialize()
    .open("def a use a use b")
    .diagnostics(
      Some(1),
      vec![lsp_types::Diagnostic {
        code: Some(lsp_types::NumberOrString::String("undefined_name".into())),
        message: "undefined bar `b`".into(),
        range: Test::range(16, 17),
        severity: Some(lsp_types::DiagnosticSeverity::ERROR),
        source: Some("langue".into()),
        ..lsp_types::Diagnostic::default()
      }],
    )
    .request::<request::SemanticTokensFullRequest>(
      lsp_types::SemanticTokensParams {
        partial_result_params: lsp_types::PartialResultParams::default(),
        text_document: lsp_types::TextDocumentIdentifier::new(Test::uri()),
        work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
      },
      Some(lsp_types::SemanticTokensResult::Tokens(
        lsp_types::SemanticTokens {
          data: vec![
            token(0, 3, 0, 1),
            token(4, 1, 1, 0),
            token(2, 3, 0, 1),
            token(4, 1, 0, 0),
            token(2, 3, 0, 1),
          ],
          result_id: Some("1".into()),
        },
      )),
    )
    .run();
}

#[test]
fn snapshot() {
  let (sender, client) = crossbeam_channel::unbounded();

  let mut server = Server::new(sender, NAMES.parse::<Language>().unwrap(), ());

  server.phase = Phase::Initialized;

  for message in [
    json!({
      "method": "textDocument/didOpen",
      "params": {
        "textDocument": {
          "uri": "file:///foo",
          "languageId": "foo",
          "version": 1,
          "text": "def a",
        },
      },
    }),
    json!({
      "id": 0,
      "method": "textDocument/hover",
      "params": {
        "textDocument": {"uri": "file:///foo"},
        "position": {"line": 0, "character": 4},
      },
    }),
    json!({
      "method": "textDocument/didChange",
      "params": {
        "textDocument": {"uri": "file:///foo", "version": 2},
        "contentChanges": [{"text": "def b"}],
      },
    }),
  ] {
    server.handle(Event::from(
      serde_json::from_value::<lsp_server::Message>(message).unwrap(),
    ));
  }

  settle(&mut server);

  assert_eq!(
    client
      .try_iter()
      .map(|message| serde_json::to_value(message).unwrap())
      .collect::<Vec<Value>>(),
    vec![
      json!({
        "method": "textDocument/publishDiagnostics",
        "params": {"uri": "file:///foo", "diagnostics": [], "version": 1},
      }),
      json!({
        "method": "textDocument/publishDiagnostics",
        "params": {"uri": "file:///foo", "diagnostics": [], "version": 2},
      }),
      json!({
        "id": 0,
        "result": {
          "contents": {"kind": "plaintext", "value": "bar a"},
          "range": {
            "start": {"line": 0, "character": 4},
            "end": {"line": 0, "character": 5},
          },
        },
      }),
    ],
  );
}

#[test]
fn unused() {
  Test::new(&NAMES.replace("hoisted", "hoisted @unused"))
    .initialize()
    .open("def a")
    .diagnostics(
      Some(1),
      vec![lsp_types::Diagnostic {
        code: Some(lsp_types::NumberOrString::String(
          "unused_definition".into(),
        )),
        message: "unused bar `a`".into(),
        range: Test::range(4, 5),
        severity: Some(lsp_types::DiagnosticSeverity::WARNING),
        source: Some("langue".into()),
        tags: Some(vec![lsp_types::DiagnosticTag::UNNECESSARY]),
        ..lsp_types::Diagnostic::default()
      }],
    )
    .run();
}

#[test]
fn workspace_symbol() {
  fn params(query: &str) -> lsp_types::WorkspaceSymbolParams {
    lsp_types::WorkspaceSymbolParams {
      partial_result_params: lsp_types::PartialResultParams::default(),
      query: query.into(),
      work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
    }
  }

  fn symbol(
    name: &str,
    kind: lsp_types::SymbolKind,
    container: Option<&str>,
    uri: &lsp_types::Url,
    range: (u32, u32),
  ) -> lsp_types::WorkspaceSymbol {
    lsp_types::WorkspaceSymbol {
      container_name: container.map(Into::into),
      data: None,
      kind,
      location: lsp_types::OneOf::Left(lsp_types::Location::new(
        uri.clone(),
        Test::range(range.0, range.1),
      )),
      name: name.into(),
      tags: None,
    }
  }

  let bar = "file:///bar".parse::<lsp_types::Url>().unwrap();

  let foo = Test::uri();

  Test::new(
    r"
    grammar foo;
    kind function: hoisted;
    kind module: hoisted;
    kind variable: sequential;
    token name = /[a-z]+/;
    trivia space = /\s+/;
    Items = Item*;
    Item @inline = Function | Module | Let;
    Module @scope = 'mod' name @def(module, members) '{' Item* '}';
    Function @scope = 'fn' name @def(function, outer) '{' Item* '}';
    Let = 'let' name @def(variable) ';';
  ",
  )
  .initialize()
  .open("mod a { fn ab { let abc; } }")
  .diagnostics(Some(1), Vec::new())
  .open_at(bar.clone(), "fn b {}")
  .diagnostics_at(bar.clone(), Some(1), Vec::new())
  .request::<request::WorkspaceSymbolRequest>(
    params(""),
    Some(lsp_types::WorkspaceSymbolResponse::Nested(vec![
      symbol("b", lsp_types::SymbolKind::FUNCTION, None, &bar, (3, 4)),
      symbol("a", lsp_types::SymbolKind::MODULE, None, &foo, (4, 5)),
      symbol(
        "ab",
        lsp_types::SymbolKind::FUNCTION,
        Some("a"),
        &foo,
        (11, 13),
      ),
    ])),
  )
  .request::<request::WorkspaceSymbolRequest>(
    params("B"),
    Some(lsp_types::WorkspaceSymbolResponse::Nested(vec![
      symbol("b", lsp_types::SymbolKind::FUNCTION, None, &bar, (3, 4)),
      symbol(
        "ab",
        lsp_types::SymbolKind::FUNCTION,
        Some("a"),
        &foo,
        (11, 13),
      ),
    ])),
  )
  .run();
}
