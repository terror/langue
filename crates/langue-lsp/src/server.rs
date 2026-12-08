use super::*;

pub struct Server {
  creates: bool,
  hooks: Arc<dyn Hooks>,
  pub(crate) language: Arc<Language>,
  pub(crate) phase: Phase,
  pub(crate) pool: Pool,
  pub(crate) requests: lsp_server::ReqQueue<(), ()>,
  sender: Sender<Outgoing>,
  tokens: Arc<Tokens>,
  watching: bool,
  pub(crate) workspace: Arc<Workspace>,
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

  pub(crate) fn capabilities(
    language: &Language,
  ) -> lsp_types::ServerCapabilities {
    lsp_types::ServerCapabilities {
      call_hierarchy_provider: Some(
        lsp_types::CallHierarchyServerCapability::Simple(true),
      ),
      code_action_provider: Some(
        lsp_types::CodeActionProviderCapability::Simple(true),
      ),
      completion_provider: Some(lsp_types::CompletionOptions::default()),
      definition_provider: Some(lsp_types::OneOf::Left(true)),
      document_highlight_provider: Some(lsp_types::OneOf::Left(true)),
      document_formatting_provider: Some(lsp_types::OneOf::Left(true)),
      document_link_provider: Some(lsp_types::DocumentLinkOptions {
        resolve_provider: Some(false),
        work_done_progress_options: lsp_types::WorkDoneProgressOptions::default(
        ),
      }),
      document_range_formatting_provider: Some(lsp_types::OneOf::Left(true)),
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
              token_types: language
                .legend()
                .into_iter()
                .map(|name| lsp_types::SemanticTokenType::from(name.to_owned()))
                .collect(),
            },
            range: Some(true),
            ..lsp_types::SemanticTokensOptions::default()
          },
        ),
      ),
      text_document_sync: Some(lsp_types::TextDocumentSyncCapability::Kind(
        lsp_types::TextDocumentSyncKind::INCREMENTAL,
      )),
      workspace: language.imports.then(|| {
        lsp_types::WorkspaceServerCapabilities {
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
        }
      }),
      workspace_symbol_provider: Some(lsp_types::OneOf::Left(true)),
      ..lsp_types::ServerCapabilities::default()
    }
  }

  fn change(event: &Event) -> Option<lsp_types::DidChangeTextDocumentParams> {
    let Event::Notification(notification) = event else {
      return None;
    };

    if notification.method != notification::DidChangeTextDocument::METHOD {
      return None;
    }

    serde_json::from_value(notification.params.clone()).ok()
  }

  fn coalesce(event: Event, pending: &mut VecDeque<Event>) -> Event {
    let Some(mut params) = Self::change(&event) else {
      return event;
    };

    while let Some(next) = pending.front().and_then(Self::change) {
      if next.text_document.uri != params.text_document.uri {
        break;
      }

      pending.pop_front();

      params.text_document.version = next.text_document.version;

      params.content_changes.extend(next.content_changes);
    }

    Event::Notification(lsp_server::Notification::new(
      notification::DidChangeTextDocument::METHOD.into(),
      params,
    ))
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

    self.tokens.remove(&Workspace::normalize(&uri));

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
      request::CallHierarchyIncomingCalls::METHOD => {
        self.read::<request::CallHierarchyIncomingCalls, _>(
          request,
          Snapshot::call_hierarchy_incoming_calls,
        );
      }
      request::CallHierarchyOutgoingCalls::METHOD => {
        self.read::<request::CallHierarchyOutgoingCalls, _>(
          request,
          Snapshot::call_hierarchy_outgoing_calls,
        );
      }
      request::CallHierarchyPrepare::METHOD => {
        self.read::<request::CallHierarchyPrepare, _>(
          request,
          Snapshot::call_hierarchy_prepare,
        );
      }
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
      request::DocumentLinkRequest::METHOD => {
        self.read::<request::DocumentLinkRequest, _>(
          request,
          Snapshot::document_link,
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
      request::RangeFormatting::METHOD => {
        self.read::<request::RangeFormatting, _>(
          request,
          Snapshot::range_formatting,
        );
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
      request::LinkedEditingRange::METHOD => {
        self.read::<request::LinkedEditingRange, _>(
          request,
          Snapshot::linked_editing_range,
        );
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
      request::SemanticTokensFullDeltaRequest::METHOD => {
        self.read::<request::SemanticTokensFullDeltaRequest, _>(
          request,
          Snapshot::semantic_tokens_full_delta,
        );
      }
      request::SemanticTokensRangeRequest::METHOD => {
        self.read::<request::SemanticTokensRangeRequest, _>(
          request,
          Snapshot::semantic_tokens_range,
        );
      }
      request::WillRenameFiles::METHOD => {
        self.read::<request::WillRenameFiles, _>(
          request,
          Snapshot::will_rename_files,
        );
      }
      request::WorkspaceSymbolRequest::METHOD => {
        self.read::<request::WorkspaceSymbolRequest, _>(
          request,
          Snapshot::workspace_symbol,
        );
      }
      _ => self.reject(
        request.id,
        lsp_server::ErrorCode::MethodNotFound,
        "Method not found",
      ),
    }
  }

  pub(crate) fn drain_tasks(&mut self) {
    while let Ok(response) = self.pool.receiver().try_recv() {
      self.handle(Event::Task(response));
    }
  }

  pub(crate) fn handle(&mut self, event: Event) {
    match event {
      Event::Notification(notification) => {
        self.handle_notification(notification);
      }
      Event::Request(request) => self.handle_request(request),
      Event::Response(response) => {
        self.requests.outgoing.complete(response.id);
      }
      Event::Task(outgoing) => {
        if outgoing
          .id()
          .is_some_and(|id| self.requests.incoming.complete(id).is_some())
        {
          self.send(outgoing);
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

    self.creates = params
      .capabilities
      .workspace
      .as_ref()
      .and_then(|workspace| workspace.workspace_edit.as_ref())
      .and_then(|edit| edit.resource_operations.as_ref())
      .is_some_and(|operations| {
        operations.contains(&lsp_types::ResourceOperationKind::Create)
      });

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

    Arc::make_mut(&mut self.workspace)
      .add_folders(folders.into_iter().filter_map(|uri| uri.to_path()));

    self.phase = Phase::Initialized;

    self.respond::<request::Initialize>(
      request.id,
      Ok(lsp_types::InitializeResult {
        capabilities: Self::capabilities(&self.language),
        server_info: Some(lsp_types::ServerInfo {
          name: "langue".into(),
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

  pub(crate) fn new(
    sender: Sender<Outgoing>,
    language: Language,
    hooks: impl Hooks,
  ) -> Self {
    let pool =
      Pool::threads(thread::available_parallelism().map_or(1, NonZero::get));

    Self::with_pool(sender, language, hooks, pool)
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
          entry.document.lsp_diagnostics(
            entry.diagnostics,
            &uri,
            self.workspace.exports(),
          ),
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
  ) -> Outgoing {
    match result {
      Ok(result) => Outgoing::response(id, &result),
      Err(error) => lsp_server::Response {
        id,
        response_result: Err(error),
      }
      .into(),
    }
  }

  pub fn run(language: Language, hooks: impl Hooks) -> io::Result<()> {
    let (sender, receiver) = crossbeam_channel::unbounded();

    thread::spawn(move || {
      let mut input = io::stdin().lock();

      while let Ok(Some(message)) = lsp_server::Message::read(&mut input) {
        if sender.send(message).is_err() {
          break;
        }
      }
    });

    let (sender, messages) = crossbeam_channel::unbounded::<Outgoing>();

    let writer = thread::spawn(move || {
      let mut output = io::stdout().lock();

      for message in messages {
        message.write(&mut output)?;
      }

      io::Result::Ok(())
    });

    Self::new(sender, language, hooks).serve(&receiver);

    writer
      .join()
      .unwrap_or_else(|_| Err(io::Error::other("writer thread panicked")))
  }

  pub fn run_single_threaded(
    language: Language,
    hooks: impl Hooks,
  ) -> io::Result<()> {
    let mut session = Session::new(language, hooks);

    let mut input = io::stdin().lock();

    let mut output = io::stdout().lock();

    while !session.exited() {
      let Some(message) = lsp_server::Message::read(&mut input)? else {
        return Ok(());
      };

      for message in session.process(message) {
        message.write(&mut output)?;
      }
    }

    Ok(())
  }

  fn send(&self, message: impl Into<Outgoing>) {
    self.sender.send(message.into()).ok();
  }

  pub(crate) fn serve(mut self, receiver: &Receiver<lsp_server::Message>) {
    let mut pending = VecDeque::new();

    while self.phase != Phase::Exited {
      let Some(event) = pending.pop_front().or_else(|| self.next(receiver))
      else {
        return;
      };

      pending.extend(receiver.try_iter().map(Event::from));

      self.handle(Self::coalesce(event, &mut pending));
    }
  }

  fn snapshot(&self) -> Snapshot {
    Snapshot {
      creates: self.creates,
      hooks: self.hooks.clone(),
      language: self.language.clone(),
      tokens: self.tokens.clone(),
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

  pub(crate) fn with_pool(
    sender: Sender<Outgoing>,
    language: Language,
    hooks: impl Hooks,
    pool: Pool,
  ) -> Self {
    let workspace = Workspace::new(&language);

    Self {
      creates: false,
      hooks: Arc::new(hooks),
      language: Arc::new(language),
      phase: Phase::Uninitialized,
      pool,
      requests: lsp_server::ReqQueue::default(),
      sender,
      tokens: Arc::default(),
      watching: false,
      workspace: Arc::new(workspace),
    }
  }
}
