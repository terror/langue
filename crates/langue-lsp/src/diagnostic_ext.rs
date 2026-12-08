use super::*;

pub(crate) trait DiagnosticExt {
  fn code_actions(
    &self,
    rope: &Rope,
    uri: &lsp_types::Url,
    exports: Exports,
  ) -> Vec<lsp_types::CodeActionOrCommand>;

  fn lsp(
    &self,
    rope: &Rope,
    uri: &lsp_types::Url,
    exports: Exports,
  ) -> lsp_types::Diagnostic;
}

impl DiagnosticExt for Diagnostic {
  fn code_actions(
    &self,
    rope: &Rope,
    uri: &lsp_types::Url,
    exports: Exports,
  ) -> Vec<lsp_types::CodeActionOrCommand> {
    let diagnostic = self.lsp(rope, uri, exports);

    self
      .fixes
      .iter()
      .map(|fix| {
        lsp_types::CodeActionOrCommand::CodeAction(code_action(
          fix,
          rope,
          uri,
          diagnostic.clone(),
          self.fixes.len() == 1,
        ))
      })
      .collect()
  }

  fn lsp(
    &self,
    rope: &Rope,
    uri: &lsp_types::Url,
    exports: Exports,
  ) -> lsp_types::Diagnostic {
    let message = match &self.help {
      Some(help) => format!("{}\n\nhelp: {help}", self.message),
      None => self.message.clone(),
    };

    lsp_types::Diagnostic {
      code: self
        .code
        .map(|code| lsp_types::NumberOrString::String(code.into())),
      message,
      range: rope.lsp_range(self.range.clone()),
      related_information: (!self.labels.is_empty()).then(|| {
        self
          .labels
          .iter()
          .filter_map(|label| {
            let location = match label.file {
              Some(file) => exports.location(file, label.range.clone())?,
              None => lsp_types::Location::new(
                uri.clone(),
                rope.lsp_range(label.range.clone()),
              ),
            };

            Some(lsp_types::DiagnosticRelatedInformation {
              location,
              message: label.message.clone(),
            })
          })
          .collect()
      }),
      severity: Some(severity(self.severity)),
      source: Some("langue".into()),
      tags: (!self.tags.is_empty())
        .then(|| self.tags.iter().copied().map(tag).collect()),
      ..lsp_types::Diagnostic::default()
    }
  }
}

pub(crate) fn code_action(
  fix: &Fix,
  rope: &Rope,
  uri: &lsp_types::Url,
  diagnostic: lsp_types::Diagnostic,
  preferred: bool,
) -> lsp_types::CodeAction {
  let edits = fix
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
    is_preferred: preferred.then_some(true),
    kind: Some(lsp_types::CodeActionKind::QUICKFIX),
    title: fix.title.clone(),
    ..lsp_types::CodeAction::default()
  }
}

fn severity(severity: Severity) -> lsp_types::DiagnosticSeverity {
  match severity {
    Severity::Error => lsp_types::DiagnosticSeverity::ERROR,
    Severity::Warning => lsp_types::DiagnosticSeverity::WARNING,
  }
}

fn tag(tag: Tag) -> lsp_types::DiagnosticTag {
  match tag {
    Tag::Deprecated => lsp_types::DiagnosticTag::DEPRECATED,
    Tag::Unnecessary => lsp_types::DiagnosticTag::UNNECESSARY,
  }
}
