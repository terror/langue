use {super::*, pretty_assertions::assert_eq};

pub(crate) struct AnalyzerTest {
  expected: Vec<Diagnostic>,
  text: String,
}

impl AnalyzerTest {
  pub(crate) fn error(self, message: &str, range: Range<usize>) -> Self {
    self.expect(message, range, Severity::Error)
  }

  fn expect(
    mut self,
    message: &str,
    range: Range<usize>,
    severity: Severity,
  ) -> Self {
    self.expected.push(Diagnostic {
      labels: Vec::new(),
      message: message.into(),
      range,
      severity,
    });

    self
  }

  pub(crate) fn label(mut self, message: &str, range: Range<usize>) -> Self {
    let diagnostic = self.expected.pop().unwrap().label(message, range);
    self.expected.push(diagnostic);
    self
  }

  pub(crate) fn new(text: &str) -> Self {
    Self {
      expected: Vec::new(),
      text: text.into(),
    }
  }

  #[track_caller]
  pub(crate) fn run(self) {
    assert_eq!(
      Analyzer::analyze(&Context::new(&Parser::parse(&self.text).unwrap())),
      self.expected,
    );
  }

  pub(crate) fn warning(self, message: &str, range: Range<usize>) -> Self {
    self.expect(message, range, Severity::Warning)
  }
}
