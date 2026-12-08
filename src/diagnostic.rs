use super::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Diagnostic {
  pub code: Option<&'static str>,
  pub fixes: Vec<Fix>,
  pub help: Option<String>,
  pub labels: Vec<Label>,
  pub message: String,
  pub range: Range<usize>,
  pub severity: Severity,
  pub tags: Vec<Tag>,
}

impl Diagnostic {
  #[must_use]
  pub fn code(mut self, code: &'static str) -> Self {
    self.code = Some(code);
    self
  }

  #[cfg(feature = "server")]
  pub(crate) fn code_actions(
    &self,
    rope: &Rope,
    uri: &lsp_types::Url,
  ) -> Vec<lsp_types::CodeActionOrCommand> {
    let diagnostic = self.lsp(rope, uri);

    self
      .fixes
      .iter()
      .map(|fix| {
        lsp_types::CodeActionOrCommand::CodeAction(fix.lsp(
          rope,
          uri,
          diagnostic.clone(),
        ))
      })
      .collect()
  }

  pub(crate) fn display<'a>(
    &'a self,
    source: &'a str,
  ) -> DisplayDiagnostic<'a> {
    DisplayDiagnostic {
      diagnostic: self,
      source,
    }
  }

  #[must_use]
  pub fn fix(mut self, title: impl Into<String>, edits: Vec<Edit>) -> Self {
    self.fixes.push(Fix {
      edits,
      title: title.into(),
    });

    self
  }

  #[must_use]
  pub fn help(mut self, help: impl Into<String>) -> Self {
    self.help = Some(help.into());
    self
  }

  #[must_use]
  pub fn is_error(&self) -> bool {
    self.severity == Severity::Error
  }

  #[must_use]
  pub fn label(
    mut self,
    message: impl Into<String>,
    range: Range<usize>,
  ) -> Self {
    self.labels.push(Label {
      message: message.into(),
      range,
    });

    self
  }

  #[cfg(feature = "server")]
  pub(crate) fn lsp(
    &self,
    rope: &Rope,
    uri: &lsp_types::Url,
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
          .map(|label| lsp_types::DiagnosticRelatedInformation {
            location: lsp_types::Location::new(
              uri.clone(),
              rope.lsp_range(label.range.clone()),
            ),
            message: label.message.clone(),
          })
          .collect()
      }),
      severity: Some(self.severity.into()),
      source: Some(env!("CARGO_PKG_NAME").into()),
      tags: (!self.tags.is_empty())
        .then(|| self.tags.iter().copied().map(Into::into).collect()),
      ..lsp_types::Diagnostic::default()
    }
  }

  #[must_use]
  pub fn new(message: impl Into<String>, range: Range<usize>) -> Self {
    Self {
      code: None,
      fixes: Vec::new(),
      help: None,
      labels: Vec::new(),
      message: message.into(),
      range,
      severity: Severity::Error,
      tags: Vec::new(),
    }
  }

  #[must_use]
  pub fn tag(mut self, tag: Tag) -> Self {
    self.tags.push(tag);
    self
  }

  #[must_use]
  pub fn warning(message: impl Into<String>, range: Range<usize>) -> Self {
    Self {
      severity: Severity::Warning,
      ..Self::new(message, range)
    }
  }
}
