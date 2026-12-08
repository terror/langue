use super::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Fix {
  pub edits: Vec<Edit>,
  pub title: String,
}

impl Fix {
  #[cfg(feature = "server")]
  pub(crate) fn lsp(
    &self,
    rope: &Rope,
    uri: &lsp_types::Url,
    diagnostic: lsp_types::Diagnostic,
  ) -> lsp_types::CodeAction {
    let edits = self
      .edits
      .iter()
      .map(|edit| {
        lsp_types::TextEdit::new(
          rope.lsp_range(edit.range.clone()),
          edit.text.clone(),
        )
      })
      .collect();

    lsp_types::CodeAction {
      diagnostics: Some(vec![diagnostic]),
      edit: Some(lsp_types::WorkspaceEdit::new(HashMap::from([(
        uri.clone(),
        edits,
      )]))),
      kind: Some(lsp_types::CodeActionKind::QUICKFIX),
      title: self.title.clone(),
      ..lsp_types::CodeAction::default()
    }
  }
}
