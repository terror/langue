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

  #[must_use]
  pub fn display<'a>(&'a self, source: &'a str) -> DisplayDiagnostic<'a> {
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
      file: None,
      message: message.into(),
      range,
    });

    self
  }

  #[must_use]
  pub fn label_in(
    mut self,
    file: FileId,
    message: impl Into<String>,
    range: Range<usize>,
  ) -> Self {
    self.labels.push(Label {
      file: Some(file),
      message: message.into(),
      range,
    });

    self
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
