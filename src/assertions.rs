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
  definitions: HashMap<&'a str, Target>,
  expectations: Vec<Expectation<'a>>,
  failures: Vec<Failure>,
  file: usize,
  labels: Vec<(Label, String)>,
  targets: Vec<(&'a str, Option<Target>, String)>,
}

impl<'a> Assertions<'a> {
  fn compare(
    &mut self,
    kind: &str,
    expected: &str,
    actual: Option<&str>,
    position: Position,
  ) {
    if actual == Some(expected) {
      return;
    }

    let actual = match actual {
      Some(actual) => format!("`{actual}`"),
      None => "none".into(),
    };

    self.fail(format!(
      "expected {kind} `{expected}` at {position}, found {actual}"
    ));
  }

  pub(crate) fn completion(
    &mut self,
    expected: Option<&str>,
    actual: &[String],
    position: Position,
  ) {
    let expected = expected
      .unwrap_or_default()
      .split(',')
      .map(str::trim)
      .filter(|name| !name.is_empty())
      .collect::<BTreeSet<&str>>();

    let actual = actual
      .iter()
      .map(String::as_str)
      .collect::<BTreeSet<&str>>();

    if actual == expected {
      return;
    }

    let join = |names: BTreeSet<&str>| {
      names.into_iter().collect::<Vec<&str>>().join(", ")
    };

    self.fail(format!(
      "expected completions `{}` at {position}, found `{}`",
      join(expected),
      join(actual),
    ));
  }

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
      .find(|definition| definition.range == *range)
    else {
      self.fail(format!("expected definition at {position}"));
      return;
    };

    if let Some(label) = label
      && self
        .definitions
        .insert(
          label,
          Target {
            file: self.file,
            range: definition.range.clone(),
          },
        )
        .is_some()
    {
      self.fail(format!("duplicate label `{label}`"));
    }
  }

  pub(crate) fn definitions(&self) -> &HashMap<&'a str, Target> {
    &self.definitions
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
    self,
    diagnostics: &[Diagnostic],
  ) -> (Vec<Failure>, Vec<Diagnostic>) {
    let definitions = self.definitions.clone();

    self.finish_with(diagnostics, &definitions)
  }

  pub(crate) fn finish_with(
    mut self,
    diagnostics: &[Diagnostic],
    definitions: &HashMap<&str, Target>,
  ) -> (Vec<Failure>, Vec<Diagnostic>) {
    if let Some((_, position)) = self.labels.first() {
      let message =
        format!("label at {position} has no error or warning after it");
      self.fail(message);
    }

    for (label, actual, message) in mem::take(&mut self.targets) {
      let Some(definition) = definitions.get(label) else {
        self.fail(format!("undefined label `{label}`"));
        continue;
      };

      if actual.as_ref() != Some(definition) {
        self.fail(message);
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

  pub(crate) fn goto(
    &mut self,
    label: &'a str,
    actual: Option<Target>,
    position: Position,
  ) {
    self.targets.push((
      label,
      actual,
      format!("expected go-to-definition at {position} to reach `{label}`"),
    ));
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

  pub(crate) fn highlight(
    &mut self,
    expected: &str,
    actual: Option<&str>,
    position: Position,
  ) {
    self.compare("highlight", expected, actual, position);
  }

  pub(crate) fn hover(
    &mut self,
    expected: &str,
    actual: Option<&str>,
    position: Position,
  ) {
    self.compare("hover", expected, actual, position);
  }

  pub(crate) fn label(&mut self, label: Label, position: String) {
    self.labels.push((label, position));
  }

  pub(crate) fn new(file: usize) -> Self {
    Self {
      file,
      ..Self::default()
    }
  }

  pub(crate) fn reference(
    &mut self,
    index: &Index,
    range: &Range<usize>,
    position: Position,
    label: Option<&'a str>,
    external: &dyn Fn(&Reference) -> Option<Target>,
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
      let resolved = match reference.resolved {
        Some(definition) => Some(Target {
          file: self.file,
          range: index.definitions[definition].range.clone(),
        }),
        None => external(reference),
      };

      self.targets.push((
        label,
        resolved,
        format!("expected reference at {position} to resolve to `{label}`"),
      ));
    }
  }

  pub(crate) fn unresolved(
    &mut self,
    index: &Index,
    range: &Range<usize>,
    position: Position,
    external: &dyn Fn(&Reference) -> Option<Target>,
  ) {
    let Some(reference) = index
      .references
      .iter()
      .find(|reference| reference.range == *range)
    else {
      self.fail(format!("expected reference at {position}"));
      return;
    };

    if reference.resolved.is_some()
      || reference.builtin.is_some()
      || external(reference).is_some()
    {
      self.fail(format!("expected reference at {position} to be unresolved"));
    }
  }
}
