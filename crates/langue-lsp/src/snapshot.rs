use super::*;

pub(crate) struct Snapshot {
  pub(crate) creates: bool,
  pub(crate) hooks: Arc<dyn Hooks>,
  pub(crate) language: Arc<Language>,
  pub(crate) tokens: Arc<Tokens>,
  pub(crate) workspace: Arc<Workspace>,
}

impl Snapshot {
  pub(crate) fn call_hierarchy_incoming_calls(
    &self,
    params: &lsp_types::CallHierarchyIncomingCallsParams,
  ) -> Vec<lsp_types::CallHierarchyIncomingCall> {
    self.workspace.incoming_calls(&self.language, &params.item)
  }

  pub(crate) fn call_hierarchy_outgoing_calls(
    &self,
    params: &lsp_types::CallHierarchyOutgoingCallsParams,
  ) -> Vec<lsp_types::CallHierarchyOutgoingCall> {
    self.workspace.outgoing_calls(&self.language, &params.item)
  }

  pub(crate) fn call_hierarchy_prepare(
    &self,
    params: &lsp_types::CallHierarchyPrepareParams,
  ) -> Option<Vec<lsp_types::CallHierarchyItem>> {
    let lsp_types::TextDocumentPositionParams {
      position,
      text_document,
    } = &params.text_document_position_params;

    self.workspace.prepare_call_hierarchy(
      &self.language,
      &text_document.uri,
      *position,
    )
  }

  pub(crate) fn code_action(
    &self,
    params: &lsp_types::CodeActionParams,
  ) -> Option<lsp_types::CodeActionResponse> {
    let uri = Workspace::normalize(&params.text_document.uri);

    self.workspace.entry(&uri).map(|entry| {
      entry.document.code_actions(
        &self.language,
        entry.diagnostics,
        params.range,
        &uri,
        self.workspace.exports(),
        self.creates,
      )
    })
  }

  pub(crate) fn completion(
    &self,
    params: &lsp_types::CompletionParams,
  ) -> Option<lsp_types::CompletionResponse> {
    let lsp_types::TextDocumentPositionParams {
      position,
      text_document,
    } = &params.text_document_position;

    self.document_with_exports(&text_document.uri, |document, exports, uri| {
      lsp_types::CompletionResponse::Array(document.completions(
        &self.language,
        *position,
        uri,
        exports,
      ))
    })
  }

  fn document<T>(
    &self,
    uri: &lsp_types::Url,
    f: impl FnOnce(&Document) -> T,
  ) -> Option<T> {
    self.workspace.entry(uri).map(|entry| f(entry.document))
  }

  pub(crate) fn document_highlight(
    &self,
    params: &lsp_types::DocumentHighlightParams,
  ) -> Vec<lsp_types::DocumentHighlight> {
    let lsp_types::TextDocumentPositionParams {
      position,
      text_document,
    } = &params.text_document_position_params;

    self.workspace.highlights(&text_document.uri, *position)
  }

  pub(crate) fn document_link(
    &self,
    params: &lsp_types::DocumentLinkParams,
  ) -> Option<Vec<lsp_types::DocumentLink>> {
    let uri = &params.text_document.uri;

    self.document(uri, |document| document.document_links(uri))
  }

  pub(crate) fn document_symbol(
    &self,
    params: &lsp_types::DocumentSymbolParams,
  ) -> Option<lsp_types::DocumentSymbolResponse> {
    self.document(&params.text_document.uri, |document| {
      lsp_types::DocumentSymbolResponse::Nested(
        document.symbols(&self.language),
      )
    })
  }

  fn document_with_exports<T>(
    &self,
    uri: &lsp_types::Url,
    f: impl FnOnce(&Document, Exports, &lsp_types::Url) -> T,
  ) -> Option<T> {
    let uri = Workspace::normalize(uri);

    self
      .workspace
      .entry(&uri)
      .map(|entry| f(entry.document, self.workspace.exports(), &uri))
  }

  pub(crate) fn folding_range(
    &self,
    params: &lsp_types::FoldingRangeParams,
  ) -> Option<Vec<lsp_types::FoldingRange>> {
    self.document(&params.text_document.uri, |document| {
      document.folding_ranges(&self.language)
    })
  }

  pub(crate) fn formatting(
    &self,
    params: &lsp_types::DocumentFormattingParams,
  ) -> Option<Vec<lsp_types::TextEdit>> {
    self
      .document(&params.text_document.uri, |document| {
        document.formatting(&self.language)
      })
      .flatten()
  }

  pub(crate) fn goto_definition(
    &self,
    params: &lsp_types::GotoDefinitionParams,
  ) -> Option<lsp_types::GotoDefinitionResponse> {
    let lsp_types::TextDocumentPositionParams {
      position,
      text_document,
    } = &params.text_document_position_params;

    self
      .document_with_exports(&text_document.uri, |document, exports, uri| {
        document.location(*position, uri, exports)
      })
      .flatten()
      .map(lsp_types::GotoDefinitionResponse::Scalar)
  }

  pub(crate) fn hover(
    &self,
    params: &lsp_types::HoverParams,
  ) -> Option<lsp_types::Hover> {
    let lsp_types::TextDocumentPositionParams {
      position,
      text_document,
    } = &params.text_document_position_params;

    self
      .document_with_exports(&text_document.uri, |document, exports, uri| {
        document.hover(&self.language, &*self.hooks, *position, uri, exports)
      })
      .flatten()
  }

  pub(crate) fn linked_editing_range(
    &self,
    params: &lsp_types::LinkedEditingRangeParams,
  ) -> Option<lsp_types::LinkedEditingRanges> {
    let lsp_types::TextDocumentPositionParams {
      position,
      text_document,
    } = &params.text_document_position_params;

    self
      .workspace
      .linked_editing_ranges(&text_document.uri, *position)
  }

  pub(crate) fn prepare_rename(
    &self,
    params: &lsp_types::TextDocumentPositionParams,
  ) -> Option<lsp_types::PrepareRenameResponse> {
    self
      .document_with_exports(
        &params.text_document.uri,
        |document, exports, uri| {
          document.prepare_rename(params.position, uri, exports)
        },
      )
      .flatten()
      .map(lsp_types::PrepareRenameResponse::Range)
  }

  pub(crate) fn range_formatting(
    &self,
    params: &lsp_types::DocumentRangeFormattingParams,
  ) -> Option<Vec<lsp_types::TextEdit>> {
    self
      .document(&params.text_document.uri, |document| {
        document.range_formatting(&self.language, params.range)
      })
      .flatten()
  }

  pub(crate) fn references(
    &self,
    params: &lsp_types::ReferenceParams,
  ) -> Vec<lsp_types::Location> {
    let lsp_types::TextDocumentPositionParams {
      position,
      text_document,
    } = &params.text_document_position;

    self.workspace.occurrences(
      &text_document.uri,
      *position,
      params.context.include_declaration,
    )
  }

  pub(crate) fn rename(
    &self,
    params: &lsp_types::RenameParams,
  ) -> Result<Option<lsp_types::WorkspaceEdit>, lsp_server::ResponseError> {
    let lsp_types::TextDocumentPositionParams {
      position,
      text_document,
    } = &params.text_document_position;

    self
      .workspace
      .rename(
        &self.language,
        &text_document.uri,
        *position,
        &params.new_name,
      )
      .map_err(|message| lsp_server::ResponseError {
        code: lsp_server::ErrorCode::InvalidParams as i32,
        data: None,
        message,
      })
  }

  pub(crate) fn selection_range(
    &self,
    params: &lsp_types::SelectionRangeParams,
  ) -> Option<Vec<lsp_types::SelectionRange>> {
    self.document(&params.text_document.uri, |document| {
      params
        .positions
        .iter()
        .map(|&position| {
          document.selection_range(position).unwrap_or_else(|| {
            lsp_types::SelectionRange {
              parent: None,
              range: lsp_types::Range::new(position, position),
            }
          })
        })
        .collect()
    })
  }

  pub(crate) fn semantic_tokens_full(
    &self,
    params: &lsp_types::SemanticTokensParams,
  ) -> Option<lsp_types::SemanticTokensResult> {
    self.document_with_exports(
      &params.text_document.uri,
      |document, exports, uri| {
        lsp_types::SemanticTokensResult::Tokens(self.tokens.full(
          uri,
          document.semantic_tokens(&self.language, uri, exports, None),
        ))
      },
    )
  }

  pub(crate) fn semantic_tokens_full_delta(
    &self,
    params: &lsp_types::SemanticTokensDeltaParams,
  ) -> Option<lsp_types::SemanticTokensFullDeltaResult> {
    self.document_with_exports(
      &params.text_document.uri,
      |document, exports, uri| {
        self.tokens.delta(
          uri,
          &params.previous_result_id,
          document.semantic_tokens(&self.language, uri, exports, None),
        )
      },
    )
  }

  pub(crate) fn semantic_tokens_range(
    &self,
    params: &lsp_types::SemanticTokensRangeParams,
  ) -> Option<lsp_types::SemanticTokensRangeResult> {
    self.document_with_exports(
      &params.text_document.uri,
      |document, exports, uri| {
        lsp_types::SemanticTokensRangeResult::Tokens(
          lsp_types::SemanticTokens {
            data: document.semantic_tokens(
              &self.language,
              uri,
              exports,
              Some(params.range),
            ),
            result_id: None,
          },
        )
      },
    )
  }

  pub(crate) fn will_rename_files(
    &self,
    params: &lsp_types::RenameFilesParams,
  ) -> lsp_types::WorkspaceEdit {
    self.workspace.will_rename_files(&params.files)
  }

  pub(crate) fn workspace_symbol(
    &self,
    params: &lsp_types::WorkspaceSymbolParams,
  ) -> lsp_types::WorkspaceSymbolResponse {
    lsp_types::WorkspaceSymbolResponse::Nested(
      self.workspace.symbols(&self.language, &params.query),
    )
  }
}
