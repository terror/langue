use super::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Case {
  pub diagnostics: Option<String>,
  pub format: Option<String>,
  pub name: String,
  pub source: String,
  pub tree: Option<String>,
}

impl Case {
  fn diagnostics(&self, analysis: &Analysis) -> Option<Failure> {
    let actual = render(&self.source, &analysis.diagnostics);

    let expected = self.diagnostics.clone().unwrap_or_default();

    (actual != expected).then_some(Failure::Diagnostics { actual, expected })
  }

  fn format(&self, language: &Language, parse: &Parse) -> Vec<Failure> {
    let formatted = match language.format(&self.source) {
      Ok(formatted) => formatted,
      Err(diagnostics) => {
        return self
          .unformattable(parse, &diagnostics)
          .into_iter()
          .collect();
      }
    };

    [
      self.formatted(&formatted),
      Self::idempotence(language, &formatted),
      self.tokens(language, &formatted),
    ]
    .into_iter()
    .flatten()
    .collect()
  }

  fn formatted(&self, formatted: &str) -> Option<Failure> {
    let expected = self.format.as_ref()?;

    (expected != formatted).then(|| Failure::Format {
      actual: formatted.into(),
      expected: expected.clone(),
    })
  }

  fn idempotence(language: &Language, formatted: &str) -> Option<Failure> {
    let actual = match language.format(formatted) {
      Ok(again) => again,
      Err(diagnostics) => render(formatted, &diagnostics),
    };

    (actual != formatted).then(|| Failure::Idempotence {
      actual,
      expected: formatted.into(),
    })
  }

  fn lossless(&self, parse: &Parse) -> Option<Failure> {
    let actual = parse.green.to_string();

    (actual != self.source).then(|| Failure::Lossless {
      actual,
      expected: self.source.clone(),
    })
  }

  #[must_use]
  pub fn run(&self, language: &Language) -> Vec<Failure> {
    let analysis = language.analyze(&self.source);

    let mut failures = Vec::new();

    failures.extend(self.lossless(&analysis.parse));
    failures.extend(self.tree(language, &analysis.parse));
    failures.extend(self.diagnostics(&analysis));
    failures.extend(self.format(language, &analysis.parse));

    failures
  }

  pub(crate) fn section(&mut self, section: Section) -> &mut Option<String> {
    match section {
      Section::Diagnostics => &mut self.diagnostics,
      Section::Format => &mut self.format,
      Section::Tree => &mut self.tree,
    }
  }

  fn tokens(&self, language: &Language, formatted: &str) -> Option<Failure> {
    let expected = tokens(language, &self.source);

    let actual = tokens(language, formatted);

    (actual != expected).then_some(Failure::Tokens { actual, expected })
  }

  fn tree(&self, language: &Language, parse: &Parse) -> Option<Failure> {
    let expected = self.tree.as_ref()?;

    let actual = language.tree(parse).to_string();

    (actual != *expected).then(|| Failure::Tree {
      actual,
      expected: expected.clone(),
    })
  }

  fn unformattable(
    &self,
    parse: &Parse,
    diagnostics: &[Diagnostic],
  ) -> Option<Failure> {
    let actual = render(&self.source, diagnostics);

    match &self.format {
      Some(expected) => Some(Failure::Format {
        actual,
        expected: expected.clone(),
      }),
      None if parse.errors.is_empty() => Some(Failure::Unformattable {
        diagnostics: actual,
      }),
      None => None,
    }
  }
}

fn render(text: &str, diagnostics: &[Diagnostic]) -> String {
  diagnostics
    .iter()
    .map(|diagnostic| {
      let prefix = &text[..diagnostic.range.start];

      let start = prefix.rfind('\n').map_or(0, |newline| newline + 1);

      let line = prefix.matches('\n').count() + 1;

      let column = prefix[start..].chars().count() + 1;

      let severity = match diagnostic.severity {
        Severity::Error => "error",
        Severity::Warning => "warning",
      };

      format!("{line}:{column}: {severity}: {}\n", diagnostic.message)
    })
    .collect::<Vec<String>>()
    .concat()
}

fn tokens(language: &Language, text: &str) -> String {
  language
    .lex(text)
    .into_iter()
    .map(|lexeme| (lexeme.kind, &text[lexeme.range]))
    .filter(|(kind, token)| !language.trivia(*kind) || !token.trim().is_empty())
    .map(|(kind, token)| format!("{} {token:?}\n", language.name(kind)))
    .collect::<Vec<String>>()
    .concat()
}

#[cfg(test)]
mod tests {
  use {super::*, indoc::indoc, pretty_assertions::assert_eq};

  #[test]
  fn run() {
    #[track_caller]
    fn case(fixture: &str, expected: &[Failure]) {
      let language =
        r"grammar foo; token bar = /[a-z]+/; trivia baz = /\s+/; Qux = bar*;"
          .parse::<Language>()
          .unwrap();

      let fixture = fixture.parse::<Fixture>().unwrap();

      assert_eq!(fixture.cases[0].run(&language), expected);
    }

    case(
      indoc! {r#"
        === foo
        a  b
        --- tree
        ROOT@0..5
          Qux@0..4
            bar@0..1 "a"
            baz@1..3 "  "
            bar@3..4 "b"
          baz@4..5 "\n"
        --- format
        a b
      "#},
      &[],
    );

    case(
      indoc! {"
        === foo
        a
        --- tree
        --- format
        b
      "},
      &[
        Failure::Tree {
          actual: indoc! {r#"
            ROOT@0..2
              Qux@0..1
                bar@0..1 "a"
              baz@1..2 "\n"
          "#}
          .into(),
          expected: String::new(),
        },
        Failure::Format {
          actual: "a\n".into(),
          expected: "b\n".into(),
        },
      ],
    );

    case(
      indoc! {"
        === foo
        A
      "},
      &[Failure::Diagnostics {
        actual: "1:1: error: expected one of `bar`, end of file, found `A`\n"
          .into(),
        expected: String::new(),
      }],
    );

    case(
      indoc! {"
        === foo
        A
        --- format
        a
        --- diagnostics
        1:1: error: expected one of `bar`, end of file, found `A`
      "},
      &[Failure::Format {
        actual: "1:1: error: expected one of `bar`, end of file, found `A`\n"
          .into(),
        expected: "a\n".into(),
      }],
    );
  }
}
