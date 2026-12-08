use super::*;

#[derive(Debug)]
pub(crate) struct Expectation<'a> {
  pub(crate) code: Option<&'a str>,
  pub(crate) help: Option<&'a str>,
  pub(crate) labels: Vec<Label>,
  pub(crate) line: Range<usize>,
  pub(crate) message: Option<&'a str>,
  pub(crate) position: String,
  pub(crate) range: Option<Range<usize>>,
  pub(crate) severity: Severity,
}

impl Expectation<'_> {
  pub(crate) fn matches(&self, diagnostic: &Diagnostic) -> bool {
    let position = match &self.range {
      Some(range) => diagnostic.range == *range,
      None => {
        self.line.contains(&diagnostic.range.start)
          || self.line.end == diagnostic.range.start
      }
    };

    position
      && diagnostic.severity == self.severity
      && self.code.is_none_or(|code| diagnostic.code == Some(code))
      && self
        .message
        .is_none_or(|message| diagnostic.message == message)
      && self
        .help
        .is_none_or(|help| diagnostic.help.as_deref() == Some(help))
      && (self.labels.is_empty() || diagnostic.labels == self.labels)
  }
}
