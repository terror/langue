use super::*;

#[derive(Debug)]
struct Expectation<'a> {
  code: Option<&'a str>,
  help: Option<&'a str>,
  labels: Vec<Label>,
  line: Range<usize>,
  message: Option<&'a str>,
  position: String,
  range: Option<Range<usize>>,
  severity: Severity,
}

impl Expectation<'_> {
  fn matches(&self, diagnostic: &Diagnostic) -> bool {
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

#[derive(Debug, Default)]
pub(crate) struct Assertions<'a> {
  definitions: HashMap<&'a str, usize>,
  expectations: Vec<Expectation<'a>>,
  failures: Vec<Failure>,
  labels: Vec<(Label, String)>,
  references: Vec<(&'a str, Option<usize>, Position)>,
}

impl<'a> Assertions<'a> {
  pub(crate) fn definition(
    &mut self,
    index: &Index,
    range: &Range<usize>,
    position: Position,
    label: Option<&'a str>,
  ) {
    let Some(definition) = index
      .definitions
      .iter()
      .position(|definition| definition.range == *range)
    else {
      self.fail(format!("expected definition at {position}"));
      return;
    };

    if let Some(label) = label
      && self.definitions.insert(label, definition).is_some()
    {
      self.fail(format!("duplicate label `{label}`"));
    }
  }

  pub(crate) fn diagnostic(
    &mut self,
    severity: Severity,
    code: Option<&'a str>,
    message: Option<&'a str>,
    line: Range<usize>,
    range: Option<Range<usize>>,
    position: String,
  ) {
    let labels = mem::take(&mut self.labels)
      .into_iter()
      .map(|(label, _)| label)
      .collect();

    self.expectations.push(Expectation {
      code,
      help: None,
      labels,
      line,
      message,
      position,
      range,
      severity,
    });
  }

  pub(crate) fn fail(&mut self, message: String) {
    self.failures.push(Failure::Marker { message });
  }

  pub(crate) fn finish(
    mut self,
    diagnostics: &[Diagnostic],
  ) -> (Vec<Failure>, Vec<Diagnostic>) {
    if let Some((_, position)) = self.labels.first() {
      let message =
        format!("label at {position} has no error or warning after it");
      self.fail(message);
    }

    for (label, resolved, position) in mem::take(&mut self.references) {
      let Some(definition) = self.definitions.get(label) else {
        self.fail(format!("undefined label `{label}`"));
        continue;
      };

      if resolved != Some(*definition) {
        self.fail(format!(
          "expected reference at {position} to resolve to `{label}`"
        ));
      }
    }

    let mut unclaimed = diagnostics.to_vec();

    for expectation in mem::take(&mut self.expectations) {
      let Some(claimed) = unclaimed
        .iter()
        .position(|diagnostic| expectation.matches(diagnostic))
      else {
        self.fail(format!(
          "no {} matches marker at {}",
          expectation.severity, expectation.position,
        ));
        continue;
      };

      unclaimed.remove(claimed);
    }

    (self.failures, unclaimed)
  }

  pub(crate) fn help(&mut self, help: &'a str, position: &str) {
    match self.expectations.last_mut() {
      Some(expectation) if expectation.help.is_none() => {
        expectation.help = Some(help);
      }
      _ => self.fail(format!(
        "help at {position} has no error or warning before it"
      )),
    }
  }

  pub(crate) fn label(&mut self, label: Label, position: String) {
    self.labels.push((label, position));
  }

  pub(crate) fn reference(
    &mut self,
    index: &Index,
    range: &Range<usize>,
    position: Position,
    label: Option<&'a str>,
  ) {
    let Some(reference) = index
      .references
      .iter()
      .find(|reference| reference.range == *range)
    else {
      self.fail(format!("expected reference at {position}"));
      return;
    };

    if let Some(label) = label {
      self.references.push((label, reference.resolved, position));
    }
  }
}
