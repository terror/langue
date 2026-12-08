use {
  self::{
    cursor::Cursor, document::Document, entry::Entry, event::Event,
    exports::Exports, outline::Outline, phase::Phase, pool::Pool,
    snapshot::Snapshot, source::Source, symbol::Symbol, workspace::Workspace,
  },
  super::*,
  crossbeam_channel::{Receiver, Sender},
  lsp_types::{
    notification::{self, Notification},
    request::{self, Request},
  },
  std::{
    num::NonZero,
    panic::{self, AssertUnwindSafe},
    sync::Arc,
    thread,
  },
};

mod cursor;
mod document;
mod entry;
mod event;
mod exports;
mod outline;
mod phase;
mod pool;
mod snapshot;
mod source;
mod symbol;
mod workspace;

pub struct Server {
  hooks: Arc<dyn Hooks>,
  language: Arc<Language>,
  phase: Phase,
  pool: Pool,
  requests: lsp_server::ReqQueue<(), ()>,
  sender: Sender<lsp_server::Message>,
  watching: bool,
  workspace: Arc<Workspace>,
}

impl Server {
  fn cancel(&mut self, params: lsp_types::CancelParams) {
    let id = match params.id {
      lsp_types::NumberOrString::Number(id) => lsp_server::RequestId::from(id),
      lsp_types::NumberOrString::String(id) => lsp_server::RequestId::from(id),
    };

    if let Some(response) = self.requests.incoming.cancel(id) {
      self.send(response);
    }
  }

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

  fn did_change(&mut self, params: lsp_types::DidChangeTextDocumentParams) {
    self.update(|workspace, language, hooks| {
      workspace.change(
        language,
        hooks,
        &params.text_document.uri,
        params.content_changes,
        params.text_document.version,
      )
    });
  }

  fn did_change_watched_files(
    &mut self,
    params: lsp_types::DidChangeWatchedFilesParams,
  ) {
    self.update(|workspace, language, hooks| {
      workspace.reload(
        language,
        hooks,
        params.changes.into_iter().map(|change| change.uri),
      )
    });
  }

  fn did_close(&mut self, params: lsp_types::DidCloseTextDocumentParams) {
    let uri = params.text_document.uri;

    self.update(|workspace, language, hooks| {
      workspace.close(language, hooks, &uri)
    });
  }

  fn did_open(&mut self, params: lsp_types::DidOpenTextDocumentParams) {
    let document = params.text_document;

    self.update(|workspace, language, hooks| {
      workspace.open(
        language,
        hooks,
        &document.uri,
        &document.text,
        document.version,
      )
    });
  }

  fn dispatch(&mut self, request: lsp_server::Request) {
    match request.method.as_str() {
      request::CodeActionRequest::METHOD => {
        self.read::<request::CodeActionRequest, _>(
          request,
          Snapshot::code_action,
        );
      }
      request::Completion::METHOD => {
        self.read::<request::Completion, _>(request, Snapshot::completion);
      }
      request::DocumentHighlightRequest::METHOD => {
        self.read::<request::DocumentHighlightRequest, _>(
          request,
          Snapshot::document_highlight,
        );
      }
      request::DocumentSymbolRequest::METHOD => {
        self.read::<request::DocumentSymbolRequest, _>(
          request,
          Snapshot::document_symbol,
        );
      }
      request::FoldingRangeRequest::METHOD => {
        self.read::<request::FoldingRangeRequest, _>(
          request,
          Snapshot::folding_range,
        );
      }
      request::Formatting::METHOD => {
        self.read::<request::Formatting, _>(request, Snapshot::formatting);
      }
      request::GotoDefinition::METHOD => {
        self.read::<request::GotoDefinition, _>(
          request,
          Snapshot::goto_definition,
        );
      }
      request::HoverRequest::METHOD => {
        self.read::<request::HoverRequest, _>(request, Snapshot::hover);
      }
      request::PrepareRenameRequest::METHOD => {
        self.read::<request::PrepareRenameRequest, _>(
          request,
          Snapshot::prepare_rename,
        );
      }
      request::References::METHOD => {
        self.read::<request::References, _>(request, Snapshot::references);
      }
      request::Rename::METHOD => {
        self.try_read::<request::Rename>(request, Snapshot::rename);
      }
      request::SelectionRangeRequest::METHOD => {
        self.read::<request::SelectionRangeRequest, _>(
          request,
          Snapshot::selection_range,
        );
      }
      request::SemanticTokensFullRequest::METHOD => {
        self.read::<request::SemanticTokensFullRequest, _>(
          request,
          Snapshot::semantic_tokens_full,
        );
      }
      _ => self.reject(
        request.id,
        lsp_server::ErrorCode::MethodNotFound,
        "Method not found",
      ),
    }
  }

  fn handle(&mut self, event: Event) {
    match event {
      Event::Notification(notification) => {
        self.handle_notification(notification);
      }
      Event::Request(request) => self.handle_request(request),
      Event::Response(response) => {
        self.requests.outgoing.complete(response.id);
      }
      Event::Task(response) => {
        if self.requests.incoming.complete(&response.id).is_some() {
          self.send(response);
        }
      }
    }
  }

  fn handle_notification(&mut self, notification: lsp_server::Notification) {
    if notification.method == notification::Exit::METHOD {
      self.phase = Phase::Exited;
      return;
    }

    if self.phase != Phase::Initialized {
      return;
    }

    match notification.method.as_str() {
      notification::Cancel::METHOD => {
        self.notify::<notification::Cancel>(notification, Self::cancel);
      }
      notification::DidChangeTextDocument::METHOD => {
        self.notify::<notification::DidChangeTextDocument>(
          notification,
          Self::did_change,
        );
      }
      notification::DidChangeWatchedFiles::METHOD => {
        self.notify::<notification::DidChangeWatchedFiles>(
          notification,
          Self::did_change_watched_files,
        );
      }
      notification::DidCloseTextDocument::METHOD => {
        self.notify::<notification::DidCloseTextDocument>(
          notification,
          Self::did_close,
        );
      }
      notification::DidOpenTextDocument::METHOD => {
        self.notify::<notification::DidOpenTextDocument>(
          notification,
          Self::did_open,
        );
      }
      notification::Initialized::METHOD => self.initialized(),
      _ => {}
    }
  }

  fn handle_request(&mut self, request: lsp_server::Request) {
    match (self.phase, request.method.as_str()) {
      (Phase::Uninitialized, request::Initialize::METHOD) => {
        self.initialize(request);
      }
      (Phase::Uninitialized, _) => self.reject(
        request.id,
        lsp_server::ErrorCode::ServerNotInitialized,
        "Server not initialized",
      ),
      (Phase::Initialized, request::Initialize::METHOD)
      | (Phase::Exited | Phase::ShutDown, _) => self.reject(
        request.id,
        lsp_server::ErrorCode::InvalidRequest,
        "Invalid request",
      ),
      (Phase::Initialized, request::Shutdown::METHOD) => {
        self.phase = Phase::ShutDown;
        self.respond::<request::Shutdown>(request.id, Ok(()));
      }
      (Phase::Initialized, _) => self.dispatch(request),
    }
  }

  fn initialize(&mut self, request: lsp_server::Request) {
    let params = match Self::params::<request::Initialize>(request.params) {
      Ok(params) => params,
      Err(error) => {
        self.respond::<request::Initialize>(request.id, Err(error));
        return;
      }
    };

    self.watching = params
      .capabilities
      .workspace
      .as_ref()
      .and_then(|workspace| workspace.did_change_watched_files)
      .and_then(|capabilities| capabilities.dynamic_registration)
      .unwrap_or_default();

    let folders = match params.workspace_folders {
      Some(folders) => folders.into_iter().map(|folder| folder.uri).collect(),
      None => params.root_uri.into_iter().collect::<Vec<lsp_types::Url>>(),
    };

    Arc::make_mut(&mut self.workspace).add_folders(
      folders
        .into_iter()
        .filter_map(|uri| uri.to_file_path().ok()),
    );

    self.phase = Phase::Initialized;

    self.respond::<request::Initialize>(
      request.id,
      Ok(lsp_types::InitializeResult {
        capabilities: Self::capabilities(&self.language),
        server_info: Some(lsp_types::ServerInfo {
          name: env!("CARGO_PKG_NAME").into(),
          version: Some(env!("CARGO_PKG_VERSION").into()),
        }),
      }),
    );
  }

  fn initialized(&mut self) {
    if !self.watching {
      return;
    }

    let options = lsp_types::DidChangeWatchedFilesRegistrationOptions {
      watchers: vec![lsp_types::FileSystemWatcher {
        glob_pattern: lsp_types::GlobPattern::String("**/*".into()),
        kind: None,
      }],
    };

    let request = self.requests.outgoing.register(
      request::RegisterCapability::METHOD.into(),
      lsp_types::RegistrationParams {
        registrations: vec![lsp_types::Registration {
          id: "watched-files".into(),
          method: notification::DidChangeWatchedFiles::METHOD.into(),
          register_options: serde_json::to_value(options).ok(),
        }],
      },
      (),
    );

    self.send(request);
  }

  fn new(
    sender: Sender<lsp_server::Message>,
    language: Language,
    hooks: impl Hooks,
  ) -> Self {
    let workspace = Workspace::new(&language);

    Self {
      hooks: Arc::new(hooks),
      language: Arc::new(language),
      phase: Phase::Uninitialized,
      pool: Pool::new(thread::available_parallelism().map_or(1, NonZero::get)),
      requests: lsp_server::ReqQueue::default(),
      sender,
      watching: false,
      workspace: Arc::new(workspace),
    }
  }

  fn next(&self, receiver: &Receiver<lsp_server::Message>) -> Option<Event> {
    crossbeam_channel::select! {
      recv(receiver) -> message => message.ok().map(Event::from),
      recv(self.pool.receiver()) -> response => response.ok().map(Event::Task),
    }
  }

  fn notify<N: Notification>(
    &mut self,
    notification: lsp_server::Notification,
    handler: fn(&mut Self, N::Params),
  ) {
    if let Ok(params) = serde_json::from_value::<N::Params>(notification.params)
    {
      handler(self, params);
    }
  }

  fn params<R: Request>(
    params: serde_json::Value,
  ) -> Result<R::Params, lsp_server::ResponseError> {
    serde_json::from_value::<R::Params>(params).map_err(|error| {
      lsp_server::ResponseError {
        code: lsp_server::ErrorCode::InvalidParams as i32,
        data: None,
        message: error.to_string(),
      }
    })
  }

  fn publish(&self, uri: lsp_types::Url) {
    let (diagnostics, version) =
      self.workspace.entry(&uri).map_or_default(|entry| {
        (
          entry.document.lsp_diagnostics(&entry.diagnostics, &uri),
          Some(entry.version),
        )
      });

    self.send(lsp_server::Notification::new(
      notification::PublishDiagnostics::METHOD.into(),
      lsp_types::PublishDiagnosticsParams {
        diagnostics,
        uri,
        version,
      },
    ));
  }

  fn read<R, T>(
    &mut self,
    request: lsp_server::Request,
    handler: fn(&Snapshot, &R::Params) -> T,
  ) where
    R: Request + 'static,
    R::Params: Send,
    T: Into<R::Result> + 'static,
  {
    self.try_read::<R>(request, move |snapshot, params| {
      Ok(handler(snapshot, params).into())
    });
  }

  fn reject(
    &self,
    id: lsp_server::RequestId,
    code: lsp_server::ErrorCode,
    message: &str,
  ) {
    self.send(lsp_server::Response::new_err(
      id,
      code as i32,
      message.into(),
    ));
  }

  fn respond<R: Request>(
    &self,
    id: lsp_server::RequestId,
    result: Result<R::Result, lsp_server::ResponseError>,
  ) {
    self.send(Self::response::<R>(id, result));
  }

  fn response<R: Request>(
    id: lsp_server::RequestId,
    result: Result<R::Result, lsp_server::ResponseError>,
  ) -> lsp_server::Response {
    match result {
      Ok(result) => lsp_server::Response::new_ok(id, result),
      Err(error) => lsp_server::Response {
        id,
        response_result: Err(error),
      },
    }
  }

  pub fn run(language: Language, hooks: impl Hooks) -> io::Result<()> {
    let (connection, threads) = lsp_server::Connection::stdio();

    Self::new(connection.sender, language, hooks).serve(&connection.receiver);

    threads.join()
  }

  fn send(&self, message: impl Into<lsp_server::Message>) {
    self.sender.send(message.into()).ok();
  }

  fn serve(mut self, receiver: &Receiver<lsp_server::Message>) {
    while self.phase != Phase::Exited {
      let Some(event) = self.next(receiver) else {
        return;
      };

      self.handle(event);
    }
  }

  fn snapshot(&self) -> Snapshot {
    Snapshot {
      hooks: self.hooks.clone(),
      language: self.language.clone(),
      workspace: self.workspace.clone(),
    }
  }

  fn try_read<R>(
    &mut self,
    request: lsp_server::Request,
    handler: impl FnOnce(
      &Snapshot,
      &R::Params,
    ) -> Result<R::Result, lsp_server::ResponseError>
    + Send
    + 'static,
  ) where
    R: Request + 'static,
    R::Params: Send,
  {
    let params = match Self::params::<R>(request.params) {
      Ok(params) => params,
      Err(error) => {
        self.respond::<R>(request.id, Err(error));
        return;
      }
    };

    let id = request.id;

    self.requests.incoming.register(id.clone(), ());

    let snapshot = self.snapshot();

    self.pool.spawn(id.clone(), move || {
      Self::response::<R>(id, handler(&snapshot, &params))
    });
  }

  fn update(
    &mut self,
    f: impl FnOnce(&mut Workspace, &Language, &dyn Hooks) -> Vec<lsp_types::Url>,
  ) {
    let uris = f(
      Arc::make_mut(&mut self.workspace),
      &self.language,
      &*self.hooks,
    );

    for uri in uris {
      self.publish(uri);
    }
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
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
    client: Receiver<lsp_server::Message>,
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
      let language = grammar.parse::<Language>().unwrap();

      let capabilities = Server::capabilities(&language);

      let (sender, client) = crossbeam_channel::unbounded();

      Self {
        capabilities,
        client,
        server: Server::new(sender, language, hooks),
        steps: Vec::new(),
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

  #[test]
  fn cancel() {
    let (sender, client) = crossbeam_channel::unbounded();

    let mut server =
      Server::new(sender, NAMES.parse::<Language>().unwrap(), ());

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

  #[test]
  fn checker() {
    Test::hooks(include_str!("../examples/langue.langue"), Checker)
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
          source: Some(env!("CARGO_PKG_NAME").into()),
          ..lsp_types::Diagnostic::default()
        }],
      )
      .run();
  }

  #[test]
  fn code_action() {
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
      .run();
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
  fn completion_member() {
    Test::new(MEMBERS)
      .initialize()
      .open("mod a { let b; } let c; use a.")
      .diagnostics(
        Some(1),
        vec![lsp_types::Diagnostic {
          message: "expected `name`, found end of file".into(),
          range: Test::range(30, 30),
          severity: Some(lsp_types::DiagnosticSeverity::ERROR),
          source: Some("langue".into()),
          ..lsp_types::Diagnostic::default()
        }],
      )
      .request::<request::Completion>(
        lsp_types::CompletionParams {
          context: None,
          partial_result_params: lsp_types::PartialResultParams::default(),
          text_document_position: Test::position(30),
          work_done_progress_params: lsp_types::WorkDoneProgressParams::default(
          ),
        },
        Some(lsp_types::CompletionResponse::Array(vec![
          lsp_types::CompletionItem {
            detail: Some("variable".into()),
            label: "b".into(),
            ..lsp_types::CompletionItem::default()
          },
        ])),
      )
      .run();
  }

  #[test]
  fn completion_scope() {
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
          message: "expected one of `'fn'`, `'}'`, `'let'`, found `name` `c`"
            .into(),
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
    .run();
  }

  #[test]
  fn definition() {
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
  fn exports_extension() {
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
      .run();
  }

  #[test]
  fn exports_ignored() {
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
      .run();
  }

  #[test]
  fn exports_outside_folders() {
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
      .run();
  }

  #[test]
  fn exports_reopen() {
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
      .run();
  }

  #[test]
  fn exports_root_uri() {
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
      .run();
  }

  #[test]
  fn exports_scan() {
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
      .run();
  }

  #[test]
  fn exports_watch() {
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
  fn formatting() {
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
      .run();
  }

  #[test]
  fn hooks() {
    struct Foo;

    impl Hooks for Foo {
      fn hover(&self, token: &SyntaxToken) -> Option<String> {
        Some(token.text().into())
      }

      fn validate(&self, root: &SyntaxNode, diagnostics: &mut Vec<Diagnostic>) {
        diagnostics.push(Diagnostic::warning(root.to_string(), 0..1));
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
          work_done_progress_params: lsp_types::WorkDoneProgressParams::default(
          ),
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
  fn hover() {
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
              "name": env!("CARGO_PKG_NAME"),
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
  fn members() {
    Test::new(MEMBERS)
      .initialize()
      .open("mod a { let b; } let b; use a.b; use b;")
      .diagnostics(Some(1), Vec::new())
      .request::<request::GotoDefinition>(
        lsp_types::GotoDefinitionParams {
          partial_result_params: lsp_types::PartialResultParams::default(),
          text_document_position_params: Test::position(30),
          work_done_progress_params: lsp_types::WorkDoneProgressParams::default(
          ),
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
          work_done_progress_params: lsp_types::WorkDoneProgressParams::default(
          ),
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
          work_done_progress_params: lsp_types::WorkDoneProgressParams::default(
          ),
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
      client: &Receiver<lsp_server::Message>,
      published: &mut BTreeMap<lsp_types::Url, Vec<lsp_types::Diagnostic>>,
      message: lsp_server::Message,
    ) -> Option<lsp_server::Response> {
      server.handle(Event::from(message));

      settle(server);

      let messages = client.try_iter().collect::<Vec<lsp_server::Message>>();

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

            text
              .replace_range(offset(&text, start)..offset(&text, end), &insert);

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

      let exports = Exports::new(
        &language,
        documents.iter().map(|(uri, document)| (*uri, document)),
      );

      for (uri, document) in &documents {
        let entry = workspace.entry(uri).unwrap();

        assert_eq!(entry.version, model[*uri].1);

        assert_eq!(entry.document.parse, document.parse);

        let diagnostics = document.diagnostics(&language, &(), uri, &exports);

        assert_eq!(entry.diagnostics, diagnostics);

        assert_eq!(
          published.get(*uri),
          Some(&document.lsp_diagnostics(&diagnostics, uri)),
        );

        assert_eq!(
          entry
            .document
            .semantic_tokens(&language, uri, workspace.exports()),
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
          work_done_progress_params: lsp_types::WorkDoneProgressParams::default(
          ),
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
        Err(lsp_server::ResponseError {
          code: lsp_server::ErrorCode::InvalidParams as i32,
          data: None,
          message: "`use` is not a valid `name`".into(),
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
          work_done_progress_params: lsp_types::WorkDoneProgressParams::default(
          ),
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
      .run();
  }

  #[test]
  fn snapshot() {
    let (sender, client) = crossbeam_channel::unbounded();

    let mut server =
      Server::new(sender, NAMES.parse::<Language>().unwrap(), ());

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
}
