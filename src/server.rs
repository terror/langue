use super::*;

pub struct Server {
  client: Client,
  hooks: Box<dyn Hooks>,
  language: Language,
  publishing: tokio::sync::Mutex<()>,
  watching: AtomicBool,
  workspace: RwLock<Workspace>,
}

impl Server {
  fn capabilities(language: &Language) -> lsp_types::ServerCapabilities {
    lsp_types::ServerCapabilities {
      code_action_provider: Some(
        lsp_types::CodeActionProviderCapability::Simple(true),
      ),
      completion_provider: Some(lsp_types::CompletionOptions::default()),
      definition_provider: Some(lsp_types::OneOf::Left(true)),
      document_highlight_provider: Some(lsp_types::OneOf::Left(true)),
      document_formatting_provider: Some(lsp_types::OneOf::Left(true)),
      document_symbol_provider: Some(lsp_types::OneOf::Left(true)),
      folding_range_provider: Some(
        lsp_types::FoldingRangeProviderCapability::Simple(true),
      ),
      hover_provider: Some(lsp_types::HoverProviderCapability::Simple(true)),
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
            full: Some(lsp_types::SemanticTokensFullOptions::Bool(true)),
            legend: lsp_types::SemanticTokensLegend {
              token_modifiers: vec![
                lsp_types::SemanticTokenModifier::DECLARATION,
              ],
              token_types: language
                .highlights
                .legend()
                .iter()
                .cloned()
                .map(lsp_types::SemanticTokenType::from)
                .collect(),
            },
            ..lsp_types::SemanticTokensOptions::default()
          },
        ),
      ),
      text_document_sync: Some(lsp_types::TextDocumentSyncCapability::Kind(
        lsp_types::TextDocumentSyncKind::INCREMENTAL,
      )),
      ..lsp_types::ServerCapabilities::default()
    }
  }

  fn document<T>(
    &self,
    uri: &lsp_types::Url,
    f: impl FnOnce(&Document) -> T,
  ) -> Option<T> {
    self
      .workspace
      .read()
      .unwrap()
      .entry(uri)
      .map(|entry| f(&entry.document))
  }

  fn document_with_exports<T>(
    &self,
    uri: &lsp_types::Url,
    f: impl FnOnce(&Document, &Exports, &lsp_types::Url) -> T,
  ) -> Option<T> {
    let workspace = self.workspace.read().unwrap();

    let uri = Workspace::normalize(uri);

    workspace
      .entry(&uri)
      .map(|entry| f(&entry.document, workspace.exports(), &uri))
  }

  fn new(client: Client, language: Language, hooks: impl Hooks) -> Self {
    let workspace = Workspace::new(&language);

    Self {
      client,
      hooks: Box::new(hooks),
      language,
      publishing: tokio::sync::Mutex::new(()),
      watching: AtomicBool::new(false),
      workspace: RwLock::new(workspace),
    }
  }

  async fn publish(&self, uri: lsp_types::Url) {
    let _publishing = self.publishing.lock().await;

    let (diagnostics, version) = self
      .workspace
      .read()
      .unwrap()
      .entry(&uri)
      .map_or_default(|entry| {
        (
          entry.document.lsp_diagnostics(&entry.diagnostics, &uri),
          Some(entry.version),
        )
      });

    self
      .client
      .publish_diagnostics(uri, diagnostics, version)
      .await;
  }

  pub async fn run(language: Language, hooks: impl Hooks) {
    let (service, socket) =
      LspService::new(|client| Self::new(client, language, hooks));

    tower_lsp::Server::new(tokio::io::stdin(), tokio::io::stdout(), socket)
      .serve(service)
      .await;
  }

  async fn update(
    &self,
    f: impl FnOnce(&mut Workspace, &Language, &dyn Hooks) -> Vec<lsp_types::Url>,
  ) {
    let uris = f(
      &mut self.workspace.write().unwrap(),
      &self.language,
      &*self.hooks,
    );

    for uri in uris {
      self.publish(uri).await;
    }
  }

  fn workspace<T>(&self, f: impl FnOnce(&Workspace) -> T) -> T {
    f(&self.workspace.read().unwrap())
  }
}

#[tower_lsp::async_trait]
impl LanguageServer for Server {
  async fn code_action(
    &self,
    params: lsp_types::CodeActionParams,
  ) -> jsonrpc::Result<Option<lsp_types::CodeActionResponse>> {
    let uri = Workspace::normalize(&params.text_document.uri);

    Ok(self.workspace(|workspace| {
      workspace.entry(&uri).map(|entry| {
        entry
          .document
          .code_actions(&entry.diagnostics, params.range, &uri)
      })
    }))
  }

  async fn completion(
    &self,
    params: lsp_types::CompletionParams,
  ) -> jsonrpc::Result<Option<lsp_types::CompletionResponse>> {
    let lsp_types::TextDocumentPositionParams {
      position,
      text_document,
    } = params.text_document_position;

    Ok(self.document(&text_document.uri, |document| {
      lsp_types::CompletionResponse::Array(
        document.completions(&self.language, position),
      )
    }))
  }

  async fn did_change(&self, params: lsp_types::DidChangeTextDocumentParams) {
    self
      .update(|workspace, language, hooks| {
        workspace.change(
          language,
          hooks,
          &params.text_document.uri,
          params.content_changes,
          params.text_document.version,
        )
      })
      .await;
  }

  async fn did_change_watched_files(
    &self,
    params: lsp_types::DidChangeWatchedFilesParams,
  ) {
    self
      .update(|workspace, language, hooks| {
        workspace.reload(
          language,
          hooks,
          params.changes.into_iter().map(|change| change.uri),
        )
      })
      .await;
  }

  async fn did_close(&self, params: lsp_types::DidCloseTextDocumentParams) {
    self
      .update(|workspace, language, hooks| {
        workspace.close(language, hooks, &params.text_document.uri)
      })
      .await;
  }

  async fn did_open(&self, params: lsp_types::DidOpenTextDocumentParams) {
    let document = params.text_document;

    self
      .update(|workspace, language, hooks| {
        workspace.open(
          language,
          hooks,
          &document.uri,
          &document.text,
          document.version,
        )
      })
      .await;
  }

  async fn document_highlight(
    &self,
    params: lsp_types::DocumentHighlightParams,
  ) -> jsonrpc::Result<Option<Vec<lsp_types::DocumentHighlight>>> {
    let lsp_types::TextDocumentPositionParams {
      position,
      text_document,
    } = params.text_document_position_params;

    Ok(Some(self.workspace(|workspace| {
      workspace.highlights(&text_document.uri, position)
    })))
  }

  async fn document_symbol(
    &self,
    params: lsp_types::DocumentSymbolParams,
  ) -> jsonrpc::Result<Option<lsp_types::DocumentSymbolResponse>> {
    Ok(self.document(&params.text_document.uri, |document| {
      lsp_types::DocumentSymbolResponse::Nested(
        document.symbols(&self.language),
      )
    }))
  }

  async fn folding_range(
    &self,
    params: lsp_types::FoldingRangeParams,
  ) -> jsonrpc::Result<Option<Vec<lsp_types::FoldingRange>>> {
    Ok(self.document(&params.text_document.uri, |document| {
      document.folding_ranges(&self.language)
    }))
  }

  async fn formatting(
    &self,
    params: lsp_types::DocumentFormattingParams,
  ) -> jsonrpc::Result<Option<Vec<lsp_types::TextEdit>>> {
    Ok(
      self
        .document(&params.text_document.uri, |document| {
          document.formatting(&self.language)
        })
        .flatten(),
    )
  }

  async fn goto_definition(
    &self,
    params: lsp_types::GotoDefinitionParams,
  ) -> jsonrpc::Result<Option<lsp_types::GotoDefinitionResponse>> {
    let lsp_types::TextDocumentPositionParams {
      position,
      text_document,
    } = params.text_document_position_params;

    Ok(
      self
        .document_with_exports(&text_document.uri, |document, exports, uri| {
          document.symbol(position, uri, exports)
        })
        .flatten()
        .map(|symbol| {
          lsp_types::GotoDefinitionResponse::Scalar(symbol.location)
        }),
    )
  }

  async fn hover(
    &self,
    params: lsp_types::HoverParams,
  ) -> jsonrpc::Result<Option<lsp_types::Hover>> {
    let lsp_types::TextDocumentPositionParams {
      position,
      text_document,
    } = params.text_document_position_params;

    Ok(
      self
        .document_with_exports(&text_document.uri, |document, exports, uri| {
          document.hover(&self.language, &*self.hooks, position, uri, exports)
        })
        .flatten(),
    )
  }

  async fn initialize(
    &self,
    params: lsp_types::InitializeParams,
  ) -> jsonrpc::Result<lsp_types::InitializeResult> {
    self.watching.store(
      params
        .capabilities
        .workspace
        .as_ref()
        .and_then(|workspace| workspace.did_change_watched_files)
        .and_then(|capabilities| capabilities.dynamic_registration)
        .unwrap_or_default(),
      atomic::Ordering::Relaxed,
    );

    let folders = match params.workspace_folders {
      Some(folders) => folders.into_iter().map(|folder| folder.uri).collect(),
      None => params.root_uri.into_iter().collect::<Vec<lsp_types::Url>>(),
    };

    self.workspace.write().unwrap().add_folders(
      folders
        .into_iter()
        .filter_map(|uri| uri.to_file_path().ok()),
    );

    Ok(lsp_types::InitializeResult {
      capabilities: Self::capabilities(&self.language),
      server_info: Some(lsp_types::ServerInfo {
        name: env!("CARGO_PKG_NAME").into(),
        version: Some(env!("CARGO_PKG_VERSION").into()),
      }),
    })
  }

  async fn initialized(&self, _params: lsp_types::InitializedParams) {
    if !self.watching.load(atomic::Ordering::Relaxed) {
      return;
    }

    let options = lsp_types::DidChangeWatchedFilesRegistrationOptions {
      watchers: vec![lsp_types::FileSystemWatcher {
        glob_pattern: lsp_types::GlobPattern::String("**/*".into()),
        kind: None,
      }],
    };

    self
      .client
      .register_capability(vec![lsp_types::Registration {
        id: "watched-files".into(),
        method: "workspace/didChangeWatchedFiles".into(),
        register_options: serde_json::to_value(options).ok(),
      }])
      .await
      .ok();
  }

  async fn prepare_rename(
    &self,
    params: lsp_types::TextDocumentPositionParams,
  ) -> jsonrpc::Result<Option<lsp_types::PrepareRenameResponse>> {
    Ok(
      self
        .document_with_exports(
          &params.text_document.uri,
          |document, exports, uri| {
            document.prepare_rename(params.position, uri, exports)
          },
        )
        .flatten()
        .map(lsp_types::PrepareRenameResponse::Range),
    )
  }

  async fn references(
    &self,
    params: lsp_types::ReferenceParams,
  ) -> jsonrpc::Result<Option<Vec<lsp_types::Location>>> {
    let lsp_types::TextDocumentPositionParams {
      position,
      text_document,
    } = params.text_document_position;

    Ok(Some(self.workspace(|workspace| {
      workspace.occurrences(
        &text_document.uri,
        position,
        params.context.include_declaration,
      )
    })))
  }

  async fn rename(
    &self,
    params: lsp_types::RenameParams,
  ) -> jsonrpc::Result<Option<lsp_types::WorkspaceEdit>> {
    let lsp_types::TextDocumentPositionParams {
      position,
      text_document,
    } = params.text_document_position;

    self.workspace(|workspace| {
      workspace.rename(
        &self.language,
        &text_document.uri,
        position,
        &params.new_name,
      )
    })
  }

  async fn selection_range(
    &self,
    params: lsp_types::SelectionRangeParams,
  ) -> jsonrpc::Result<Option<Vec<lsp_types::SelectionRange>>> {
    Ok(self.document(&params.text_document.uri, |document| {
      params
        .positions
        .into_iter()
        .map(|position| {
          document.selection_range(position).unwrap_or_else(|| {
            lsp_types::SelectionRange {
              parent: None,
              range: lsp_types::Range::new(position, position),
            }
          })
        })
        .collect()
    }))
  }

  async fn semantic_tokens_full(
    &self,
    params: lsp_types::SemanticTokensParams,
  ) -> jsonrpc::Result<Option<lsp_types::SemanticTokensResult>> {
    Ok(self.document_with_exports(
      &params.text_document.uri,
      |document, exports, uri| {
        lsp_types::SemanticTokensResult::Tokens(lsp_types::SemanticTokens {
          data: document.semantic_tokens(&self.language, uri, exports),
          result_id: None,
        })
      },
    ))
  }

  async fn shutdown(&self) -> jsonrpc::Result<()> {
    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    futures_util::{SinkExt, StreamExt},
    lsp_types::{notification, request},
    pretty_assertions::assert_eq,
    serde_json::{Value, json},
    tower_lsp::ClientSocket,
    tower_test::mock::Spawn,
  };

  struct Message {
    effect: Option<Box<dyn FnOnce()>>,
    expected: Option<jsonrpc::Response>,
    notifications: Vec<jsonrpc::Request>,
    request: jsonrpc::Request,
  }

  struct Test {
    capabilities: lsp_types::ServerCapabilities,
    messages: Vec<Message>,
    service: Spawn<LspService<Server>>,
    socket: ClientSocket,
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
      mut self,
      uri: lsp_types::Url,
      version: Option<i32>,
      diagnostics: Vec<lsp_types::Diagnostic>,
    ) -> Self {
      self.messages.last_mut().unwrap().notifications.push(
        Self::message::<notification::PublishDiagnostics>(
          lsp_types::PublishDiagnosticsParams {
            diagnostics,
            uri,
            version,
          },
        )
        .finish(),
      );

      self
    }

    fn hooks(grammar: &str, hooks: impl Hooks) -> Self {
      let language = grammar.parse::<Language>().unwrap();

      let capabilities = Server::capabilities(&language);

      let (service, socket) =
        LspService::new(|client| Server::new(client, language, hooks));

      Self {
        capabilities,
        messages: Vec::new(),
        service: Spawn::new(service),
        socket,
      }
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
            name: env!("CARGO_PKG_NAME").into(),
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

    fn message<N: notification::Notification>(
      params: N::Params,
    ) -> jsonrpc::RequestBuilder {
      jsonrpc::Request::build(N::METHOD)
        .params(serde_json::to_value(params).unwrap())
    }

    fn new(grammar: &str) -> Self {
      Self::hooks(grammar, ())
    }

    fn notification<N: notification::Notification>(
      mut self,
      params: N::Params,
    ) -> Self {
      self.messages.push(Message {
        effect: None,
        expected: None,
        notifications: Vec::new(),
        request: Self::message::<N>(params).finish(),
      });

      self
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
      mut self,
      id: i64,
      params: lsp_types::RegistrationParams,
    ) -> Self {
      self.messages.last_mut().unwrap().notifications.push(
        jsonrpc::Request::build(
          <request::RegisterCapability as request::Request>::METHOD,
        )
        .params(serde_json::to_value(params).unwrap())
        .id(id)
        .finish(),
      );

      self
    }

    fn request<R: request::Request>(
      self,
      params: R::Params,
      expected: R::Result,
    ) -> Self {
      self.respond::<R>(params, Ok(expected))
    }

    fn respond<R: request::Request>(
      mut self,
      params: R::Params,
      expected: jsonrpc::Result<R::Result>,
    ) -> Self {
      let id = i64::try_from(self.messages.len()).unwrap();

      self.messages.push(Message {
        effect: None,
        expected: Some(jsonrpc::Response::from_parts(
          id.into(),
          expected.map(|expected| serde_json::to_value(expected).unwrap()),
        )),
        notifications: Vec::new(),
        request: jsonrpc::Request::build(R::METHOD)
          .params(serde_json::to_value(params).unwrap())
          .id(id)
          .finish(),
      });

      self
    }

    async fn run(mut self) {
      for Message {
        effect,
        expected,
        notifications,
        request,
      } in self.messages
      {
        if let Some(effect) = effect {
          effect();
        }

        let response = self.service.call(request);

        tokio::pin!(response);

        let mut actual = Vec::new();

        let response = loop {
          tokio::select! {
            biased;
            Some(notification) = self.socket.next() => {
              if let Some(id) = notification.id() {
                self
                  .socket
                  .send(jsonrpc::Response::from_ok(id.clone(), Value::Null))
                  .await
                  .unwrap();
              }

              actual.push(notification);
            }
            response = &mut response => break response.unwrap(),
          }
        };

        loop {
          tokio::select! {
            biased;
            Some(notification) = self.socket.next() => actual.push(notification),
            () = async {} => break,
          }
        }

        assert_eq!(response, expected);
        assert_eq!(actual, notifications);
      }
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

      self.messages.last_mut().unwrap().effect = Some(Box::new(effect));

      self
    }
  }

  const NAMES: &str = r"
    grammar foo;
    kind bar: hoisted;
    token name = /[a-z]+/;
    trivia space = /\s+/;
    Items = (Def | Use)*;
    Def = 'def' name @def(bar);
    Use = 'use' name @ref(bar);
  ";

  #[test]
  fn capabilities() {
    assert_eq!(
      Server::capabilities(&NAMES.parse::<Language>().unwrap()),
      lsp_types::ServerCapabilities {
        code_action_provider: Some(
          lsp_types::CodeActionProviderCapability::Simple(true),
        ),
        completion_provider: Some(lsp_types::CompletionOptions::default()),
        definition_provider: Some(lsp_types::OneOf::Left(true)),
        document_formatting_provider: Some(lsp_types::OneOf::Left(true)),
        document_highlight_provider: Some(lsp_types::OneOf::Left(true)),
        document_symbol_provider: Some(lsp_types::OneOf::Left(true)),
        folding_range_provider: Some(
          lsp_types::FoldingRangeProviderCapability::Simple(true),
        ),
        hover_provider: Some(lsp_types::HoverProviderCapability::Simple(true)),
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
              full: Some(lsp_types::SemanticTokensFullOptions::Bool(true)),
              legend: lsp_types::SemanticTokensLegend {
                token_modifiers: vec![
                  lsp_types::SemanticTokenModifier::DECLARATION,
                ],
                token_types: vec!["bar".into(), "keyword".into()],
              },
              ..lsp_types::SemanticTokensOptions::default()
            },
          ),
        ),
        text_document_sync: Some(lsp_types::TextDocumentSyncCapability::Kind(
          lsp_types::TextDocumentSyncKind::INCREMENTAL,
        )),
        ..lsp_types::ServerCapabilities::default()
      },
    );
  }

  #[tokio::test]
  async fn checker() {
    Test::hooks(include_str!("../examples/langue.langue"), Checker)
      .initialize()
      .open("grammar foo; Bar = 'baz' | 'baz';")
      .diagnostics(
        Some(1),
        vec![lsp_types::Diagnostic {
          message:
            "ambiguous alternatives: both can begin with `'baz' end of file`"
              .into(),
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
          source: Some(env!("CARGO_PKG_NAME").into()),
          ..lsp_types::Diagnostic::default()
        }],
      )
      .run()
      .await;
  }

  #[tokio::test]
  async fn code_action() {
    struct Foo;

    impl Hooks for Foo {
      fn validate(
        &self,
        _root: &SyntaxNode,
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
      source: Some(env!("CARGO_PKG_NAME").into()),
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
      .run()
      .await;
  }

  #[tokio::test]
  async fn completion() {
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
          message: "expected one of `'def'`, `'use'`, end of file, found `u`"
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
      .run()
      .await;
  }

  #[tokio::test]
  async fn completion_scope() {
    fn params(character: u32) -> lsp_types::CompletionParams {
      lsp_types::CompletionParams {
        context: None,
        partial_result_params: lsp_types::PartialResultParams::default(),
        text_document_position: Test::position(character),
        work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
      }
    }

    let name = |label: &str, detail: &str| lsp_types::CompletionItem {
      detail: Some(detail.into()),
      label: label.into(),
      ..lsp_types::CompletionItem::default()
    };

    Test::new(
      r"
      grammar foo;
      kind function: hoisted;
      kind variable: sequential;
      token name = /[a-z]+/;
      trivia space = /\s+/;
      Items = Item*;
      Item @inline = Function | Let;
      Function @scope = 'fn' name @def(function, outer) '{' Item* '}';
      Let = 'let' name @def(variable) ';';
    ",
    )
    .initialize()
    .open("fn a { let b; c")
    .diagnostics(
      Some(1),
      vec![
        lsp_types::Diagnostic {
          message: "expected one of `'fn'`, `'}'`, `'let'`, found `c`".into(),
          range: Test::range(14, 15),
          severity: Some(lsp_types::DiagnosticSeverity::ERROR),
          source: Some("langue".into()),
          ..lsp_types::Diagnostic::default()
        },
        lsp_types::Diagnostic {
          message: "expected `'}'`, found end of file".into(),
          range: Test::range(15, 15),
          severity: Some(lsp_types::DiagnosticSeverity::ERROR),
          source: Some("langue".into()),
          ..lsp_types::Diagnostic::default()
        },
      ],
    )
    .request::<request::Completion>(
      params(15),
      Some(lsp_types::CompletionResponse::Array(vec![
        name("b", "variable"),
        name("a", "function"),
        lsp_types::CompletionItem {
          kind: Some(lsp_types::CompletionItemKind::KEYWORD),
          label: "fn".into(),
          ..lsp_types::CompletionItem::default()
        },
        lsp_types::CompletionItem {
          kind: Some(lsp_types::CompletionItemKind::KEYWORD),
          label: "let".into(),
          ..lsp_types::CompletionItem::default()
        },
      ])),
    )
    .run()
    .await;
  }

  #[tokio::test]
  async fn definition() {
    Test::new(NAMES)
      .initialize()
      .open("def a use a")
      .diagnostics(Some(1), Vec::new())
      .request::<request::GotoDefinition>(
        lsp_types::GotoDefinitionParams {
          partial_result_params: lsp_types::PartialResultParams::default(),
          text_document_position_params: Test::position(10),
          work_done_progress_params: lsp_types::WorkDoneProgressParams::default(
          ),
        },
        Some(lsp_types::GotoDefinitionResponse::Scalar(
          lsp_types::Location::new(Test::uri(), Test::range(4, 5)),
        )),
      )
      .run()
      .await;
  }

  #[tokio::test]
  async fn diagnostics() {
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
      .run()
      .await;
  }

  #[tokio::test]
  async fn document_highlight() {
    Test::new(NAMES)
      .initialize()
      .open("def a use a")
      .diagnostics(Some(1), Vec::new())
      .request::<request::DocumentHighlightRequest>(
        lsp_types::DocumentHighlightParams {
          partial_result_params: lsp_types::PartialResultParams::default(),
          text_document_position_params: Test::position(4),
          work_done_progress_params: lsp_types::WorkDoneProgressParams::default(
          ),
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
      .run()
      .await;
  }

  #[tokio::test]
  async fn document_symbol() {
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
    .run()
    .await;
  }

  #[tokio::test]
  async fn exports() {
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
          message: "undefined bar `a`".into(),
          range: Test::range(4, 5),
          severity: Some(lsp_types::DiagnosticSeverity::ERROR),
          source: Some("langue".into()),
          ..lsp_types::Diagnostic::default()
        }],
      )
      .run()
      .await;
  }

  #[tokio::test]
  async fn exports_imports() {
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
        message: "undefined bar `a`".into(),
        range: Test::range(4, 5),
        severity: Some(lsp_types::DiagnosticSeverity::ERROR),
        source: Some("langue".into()),
        ..lsp_types::Diagnostic::default()
      }],
    )
    .open_at(baz.clone(), "import foo use a")
    .diagnostics_at(baz, Some(1), Vec::new())
    .run()
    .await;
  }

  #[tokio::test]
  async fn exports_extension() {
    let dir = tempfile::tempdir().unwrap();

    fs::write(dir.path().join("foo.qux"), "def a").unwrap();

    let bar =
      lsp_types::Url::from_file_path(dir.path().join("bar.baz")).unwrap();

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
          message: "undefined bar `a`".into(),
          range: Test::range(4, 5),
          severity: Some(lsp_types::DiagnosticSeverity::ERROR),
          source: Some("langue".into()),
          ..lsp_types::Diagnostic::default()
        }],
      )
      .run()
      .await;
  }

  #[tokio::test]
  async fn exports_encoded() {
    let dir = tempfile::tempdir().unwrap();

    fs::create_dir(dir.path().join("@foo")).unwrap();

    fs::write(dir.path().join("@foo/bar.baz"), "def a").unwrap();

    let folder = lsp_types::Url::from_file_path(dir.path()).unwrap();

    let bar = format!("{folder}/%40foo/bar.baz")
      .parse::<lsp_types::Url>()
      .unwrap();

    let baz =
      lsp_types::Url::from_file_path(dir.path().join("baz.baz")).unwrap();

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
        lsp_types::Url::from_file_path(dir.path().join("@foo/bar.baz"))
          .unwrap(),
        Some(1),
        Vec::new(),
      )
      .diagnostics_at(
        baz,
        Some(1),
        vec![lsp_types::Diagnostic {
          message: "undefined bar `a`".into(),
          range: Test::range(4, 5),
          severity: Some(lsp_types::DiagnosticSeverity::ERROR),
          source: Some("langue".into()),
          ..lsp_types::Diagnostic::default()
        }],
      )
      .run()
      .await;
  }

  #[tokio::test]
  async fn exports_ignored() {
    let dir = tempfile::tempdir().unwrap();

    fs::create_dir(dir.path().join(".foo")).unwrap();

    fs::write(dir.path().join(".foo/bar.baz"), "def a").unwrap();

    let bar =
      lsp_types::Url::from_file_path(dir.path().join(".foo/bar.baz")).unwrap();

    let baz =
      lsp_types::Url::from_file_path(dir.path().join("baz.baz")).unwrap();

    let undefined = vec![lsp_types::Diagnostic {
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
      .run()
      .await;
  }

  #[tokio::test]
  async fn exports_navigation() {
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
          work_done_progress_params: lsp_types::WorkDoneProgressParams::default(
          ),
        },
        Some(lsp_types::GotoDefinitionResponse::Scalar(
          lsp_types::Location::new(Test::uri(), Test::range(4, 5)),
        )),
      )
      .request::<request::HoverRequest>(
        lsp_types::HoverParams {
          text_document_position_params: position,
          work_done_progress_params: lsp_types::WorkDoneProgressParams::default(
          ),
        },
        Some(lsp_types::Hover {
          contents: lsp_types::HoverContents::Markup(
            lsp_types::MarkupContent {
              kind: lsp_types::MarkupKind::PlainText,
              value: "bar a".into(),
            },
          ),
          range: Some(Test::range(4, 5)),
        }),
      )
      .request::<request::SemanticTokensFullRequest>(
        lsp_types::SemanticTokensParams {
          partial_result_params: lsp_types::PartialResultParams::default(),
          text_document: lsp_types::TextDocumentIdentifier::new(bar),
          work_done_progress_params: lsp_types::WorkDoneProgressParams::default(
          ),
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
            result_id: None,
          },
        )),
      )
      .run()
      .await;
  }

  #[tokio::test]
  async fn exports_outside_folders() {
    let dir = tempfile::tempdir().unwrap();

    fs::create_dir(dir.path().join("foo")).unwrap();

    fs::write(dir.path().join("bar.baz"), "def a").unwrap();

    let bar =
      lsp_types::Url::from_file_path(dir.path().join("bar.baz")).unwrap();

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
          message: "undefined bar `a`".into(),
          range: Test::range(4, 5),
          severity: Some(lsp_types::DiagnosticSeverity::ERROR),
          source: Some("langue".into()),
          ..lsp_types::Diagnostic::default()
        }],
      )
      .run()
      .await;
  }

  #[tokio::test]
  async fn exports_references() {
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
          work_done_progress_params: lsp_types::WorkDoneProgressParams::default(
          ),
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
          work_done_progress_params: lsp_types::WorkDoneProgressParams::default(
          ),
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
      .run()
      .await;
  }

  #[tokio::test]
  async fn exports_reopen() {
    let dir = tempfile::tempdir().unwrap();

    fs::write(dir.path().join("foo.baz"), "def a").unwrap();

    let foo =
      lsp_types::Url::from_file_path(dir.path().join("foo.baz")).unwrap();

    let bar =
      lsp_types::Url::from_file_path(dir.path().join("bar.baz")).unwrap();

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
      .run()
      .await;
  }

  #[tokio::test]
  async fn exports_root_uri() {
    let dir = tempfile::tempdir().unwrap();

    fs::write(dir.path().join("foo.baz"), "def a").unwrap();

    let bar =
      lsp_types::Url::from_file_path(dir.path().join("bar.baz")).unwrap();

    let params = lsp_types::InitializeParams {
      root_uri: Some(lsp_types::Url::from_file_path(dir.path()).unwrap()),
      ..lsp_types::InitializeParams::default()
    };

    Test::new(&NAMES.replace("hoisted", "hoisted @export"))
      .initialize_with(params)
      .open_at(bar.clone(), "use a")
      .diagnostics_at(bar, Some(1), Vec::new())
      .run()
      .await;
  }

  #[tokio::test]
  async fn exports_scan() {
    let dir = tempfile::tempdir().unwrap();

    fs::write(dir.path().join("foo.baz"), "def a").unwrap();

    let foo =
      lsp_types::Url::from_file_path(dir.path().join("foo.baz")).unwrap();

    let bar =
      lsp_types::Url::from_file_path(dir.path().join("bar.baz")).unwrap();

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
      .run()
      .await;
  }

  #[tokio::test]
  async fn exports_watch() {
    let dir = tempfile::tempdir().unwrap();

    let path = dir.path().join("foo.baz");

    fs::write(&path, "def a").unwrap();

    let foo = lsp_types::Url::from_file_path(&path).unwrap();

    let bar =
      lsp_types::Url::from_file_path(dir.path().join("bar.baz")).unwrap();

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
      .run()
      .await;
  }

  #[tokio::test]
  async fn folding_range() {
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
    .run()
    .await;
  }

  #[tokio::test]
  async fn formatting() {
    Test::new(NAMES)
      .initialize()
      .open("def  a")
      .diagnostics(Some(1), Vec::new())
      .request::<request::Formatting>(
        lsp_types::DocumentFormattingParams {
          options: lsp_types::FormattingOptions::default(),
          text_document: lsp_types::TextDocumentIdentifier::new(Test::uri()),
          work_done_progress_params: lsp_types::WorkDoneProgressParams::default(
          ),
        },
        Some(vec![lsp_types::TextEdit {
          new_text: "def a".into(),
          range: Test::range(0, 6),
        }]),
      )
      .run()
      .await;
  }

  #[tokio::test]
  async fn hooks() {
    struct Foo;

    impl Hooks for Foo {
      fn hover(&self, token: &SyntaxToken) -> Option<String> {
        Some(token.text().into())
      }

      fn validate(&self, root: &SyntaxNode, diagnostics: &mut Vec<Diagnostic>) {
        diagnostics.push(Diagnostic {
          severity: Severity::Warning,
          ..Diagnostic::new(root.to_string(), 0..1)
        });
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
          source: Some(env!("CARGO_PKG_NAME").into()),
          ..lsp_types::Diagnostic::default()
        }],
      )
      .request::<request::HoverRequest>(
        lsp_types::HoverParams {
          text_document_position_params: Test::position(1),
          work_done_progress_params: lsp_types::WorkDoneProgressParams::default(
          ),
        },
        Some(lsp_types::Hover {
          contents: lsp_types::HoverContents::Markup(
            lsp_types::MarkupContent {
              kind: lsp_types::MarkupKind::PlainText,
              value: "def".into(),
            },
          ),
          range: Some(Test::range(0, 3)),
        }),
      )
      .run()
      .await;
  }

  #[tokio::test]
  async fn hover() {
    Test::new(NAMES)
      .initialize()
      .open("def a use a")
      .diagnostics(Some(1), Vec::new())
      .request::<request::HoverRequest>(
        lsp_types::HoverParams {
          text_document_position_params: Test::position(10),
          work_done_progress_params: lsp_types::WorkDoneProgressParams::default(
          ),
        },
        Some(lsp_types::Hover {
          contents: lsp_types::HoverContents::Markup(
            lsp_types::MarkupContent {
              kind: lsp_types::MarkupKind::PlainText,
              value: "bar a".into(),
            },
          ),
          range: Some(Test::range(10, 11)),
        }),
      )
      .run()
      .await;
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

    async fn call(
      service: &mut Spawn<LspService<Server>>,
      socket: &mut ClientSocket,
      published: &mut BTreeMap<lsp_types::Url, Vec<lsp_types::Diagnostic>>,
      request: jsonrpc::Request,
    ) -> Option<jsonrpc::Response> {
      let response = service.call(request);

      tokio::pin!(response);

      let mut notifications = Vec::new();

      let response = loop {
        tokio::select! {
          biased;
          Some(notification) = socket.next() => notifications.push(notification),
          response = &mut response => break response.unwrap(),
        }
      };

      loop {
        tokio::select! {
          biased;
          Some(notification) = socket.next() => notifications.push(notification),
          () = async {} => break,
        }
      }

      for notification in notifications {
        let params = serde_json::from_value::<
          lsp_types::PublishDiagnosticsParams,
        >(notification.params().unwrap().clone())
        .unwrap();

        published.insert(params.uri, params.diagnostics);
      }

      response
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

    tokio::runtime::Builder::new_current_thread()
      .build()
      .unwrap()
      .block_on(async {
        let language = GRAMMAR.parse::<Language>().unwrap();

        let (service, mut socket) = LspService::new(|client| {
          Server::new(client, GRAMMAR.parse::<Language>().unwrap(), ())
        });

        let mut service = Spawn::new(service);

        let mut published = BTreeMap::new();

        let mut model = BTreeMap::<lsp_types::Url, (String, i32)>::new();

        call(
          &mut service,
          &mut socket,
          &mut published,
          jsonrpc::Request::build("initialize")
            .params(json!({"capabilities": {}}))
            .id(0)
            .finish(),
        )
        .await;

        call(
          &mut service,
          &mut socket,
          &mut published,
          jsonrpc::Request::build("initialized")
            .params(json!({}))
            .finish(),
        )
        .await;

        for id in 1..=draw(&tc, 11) + 1 {
          let uri = URIS[draw(&tc, URIS.len() - 1)]
            .parse::<lsp_types::Url>()
            .unwrap();

          let text = model.get(&uri).map_or_default(|(text, _)| text.clone());

          let request = match draw(&tc, 5) {
            0 => {
              let text = pieces(&tc, 8);

              let request = jsonrpc::Request::build("textDocument/didOpen")
                .params(json!({
                  "textDocument": {
                    "uri": uri,
                    "languageId": "foo",
                    "version": 1,
                    "text": text,
                  },
                }))
                .finish();

              model.insert(uri, (text, 1));

              request
            }
            1 => {
              model.remove(&uri);

              jsonrpc::Request::build("textDocument/didClose")
                .params(json!({"textDocument": {"uri": uri}}))
                .finish()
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

                text.replace_range(
                  offset(&text, start)..offset(&text, end),
                  &insert,
                );

                changes.push(json!({
                  "range": {"start": start, "end": end},
                  "text": insert,
                }));
              }

              let version =
                model.get(&uri).map_or(0, |(_, version)| version + 1);

              let request = jsonrpc::Request::build("textDocument/didChange")
                .params(json!({
                  "textDocument": {"uri": uri, "version": version},
                  "contentChanges": changes,
                }))
                .finish();

              if model.contains_key(&uri) {
                model.insert(uri, (text, version));
              }

              request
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

              jsonrpc::Request::build(method)
                .params(params)
                .id(i64::try_from(id).unwrap())
                .finish()
            }
          };

          let response =
            call(&mut service, &mut socket, &mut published, request).await;

          assert!(response.is_none_or(|response| response.is_ok()));

          let workspace = service.get_ref().inner().workspace.read().unwrap();

          let documents = model
            .iter()
            .map(|(uri, (text, _))| (uri, Document::new(&language, text)))
            .collect::<Vec<(&lsp_types::Url, Document)>>();

          let exports = Exports::new(
            &language,
            documents.iter().map(|(uri, document)| (*uri, document)),
          );

          for (uri, document) in &documents {
            let entry = workspace.entry(uri).unwrap();

            assert_eq!(entry.version, model[*uri].1);

            assert_eq!(entry.document.parse, document.parse);

            let diagnostics =
              document.diagnostics(&language, &(), uri, &exports);

            assert_eq!(entry.diagnostics, diagnostics);

            assert_eq!(
              published.get(*uri),
              Some(&document.lsp_diagnostics(&diagnostics, uri)),
            );

            assert_eq!(
              entry.document.semantic_tokens(
                &language,
                uri,
                workspace.exports()
              ),
              document.semantic_tokens(&language, uri, &exports),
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
      });
  }

  #[tokio::test]
  async fn prepare_rename() {
    Test::new(NAMES)
      .initialize()
      .open("def a use a")
      .diagnostics(Some(1), Vec::new())
      .request::<request::PrepareRenameRequest>(
        Test::position(11),
        Some(lsp_types::PrepareRenameResponse::Range(Test::range(10, 11))),
      )
      .run()
      .await;
  }

  #[tokio::test]
  async fn references() {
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
          work_done_progress_params: lsp_types::WorkDoneProgressParams::default(
          ),
        },
        Some(vec![
          lsp_types::Location::new(Test::uri(), Test::range(10, 11)),
          lsp_types::Location::new(Test::uri(), Test::range(16, 17)),
        ]),
      )
      .run()
      .await;
  }

  #[tokio::test]
  async fn rename() {
    fn params(new_name: &str) -> lsp_types::RenameParams {
      lsp_types::RenameParams {
        new_name: new_name.into(),
        text_document_position: Test::position(4),
        work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
      }
    }

    Test::new(NAMES)
      .initialize()
      .open("def a use a")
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
        Err(jsonrpc::Error::invalid_params(
          "`use` is not a valid `name`",
        )),
      )
      .run()
      .await;
  }

  #[tokio::test]
  async fn selection_range() {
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
    .run()
    .await;
  }

  #[tokio::test]
  async fn selection_range_empty() {
    Test::new(NAMES)
      .initialize()
      .open("")
      .diagnostics(Some(1), Vec::new())
      .request::<request::SelectionRangeRequest>(
        lsp_types::SelectionRangeParams {
          partial_result_params: lsp_types::PartialResultParams::default(),
          positions: vec![lsp_types::Position::new(0, 0)],
          text_document: lsp_types::TextDocumentIdentifier::new(Test::uri()),
          work_done_progress_params: lsp_types::WorkDoneProgressParams::default(
          ),
        },
        Some(vec![lsp_types::SelectionRange {
          parent: None,
          range: Test::range(0, 0),
        }]),
      )
      .run()
      .await;
  }

  #[tokio::test]
  async fn semantic_tokens() {
    let token =
      |delta_line, delta_start, length, token_type| lsp_types::SemanticToken {
        delta_line,
        delta_start,
        length,
        token_modifiers_bitset: 0,
        token_type,
      };

    Test::new(
      r"
      grammar foo;
      token bar = /[a-z]+/;
      token baz = /[0-9]+/ @highlight(number);
      trivia space = /\s+/;
      trivia comment = /#[^\n]*/;
      Qux = 'let' bar '=' baz;
    ",
    )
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
          result_id: None,
        },
      )),
    )
    .run()
    .await;
  }

  #[tokio::test]
  async fn semantic_tokens_multiline() {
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
          result_id: None,
        },
      )),
    )
    .run()
    .await;
  }

  #[tokio::test]
  async fn semantic_tokens_names() {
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
          work_done_progress_params: lsp_types::WorkDoneProgressParams::default(
          ),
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
            result_id: None,
          },
        )),
      )
      .run()
      .await;
  }

  #[tokio::test]
  async fn unused() {
    Test::new(&NAMES.replace("hoisted", "hoisted @unused"))
      .initialize()
      .open("def a")
      .diagnostics(
        Some(1),
        vec![lsp_types::Diagnostic {
          message: "unused bar `a`".into(),
          range: Test::range(4, 5),
          severity: Some(lsp_types::DiagnosticSeverity::WARNING),
          source: Some("langue".into()),
          tags: Some(vec![lsp_types::DiagnosticTag::UNNECESSARY]),
          ..lsp_types::Diagnostic::default()
        }],
      )
      .run()
      .await;
  }
}
