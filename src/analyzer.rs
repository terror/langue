use super::*;

pub(crate) struct Analyzer {
  diagnostics: Vec<Diagnostic>,
}

impl Analyzer {
  pub(crate) fn analyze(grammar: &Grammar) -> Vec<Diagnostic> {
    let mut analyzer = Self {
      diagnostics: Vec::new(),
    };

    let mut symbols = grammar
      .rules
      .iter()
      .chain(&grammar.tokens)
      .copied()
      .collect::<Vec<Token>>();

    symbols.sort_by_key(|symbol| symbol.offset);

    analyzer.duplicates(&grammar.kinds);
    analyzer.duplicates(&symbols);
    analyzer.undefined(&symbols, &grammar.references);

    analyzer.diagnostics
  }

  fn duplicates(&mut self, names: &[Token]) {
    let mut seen = HashSet::new();

    for name in names {
      if !seen.insert(name.text) {
        self.diagnostics.push(Diagnostic {
          message: format!("duplicate definition of `{}`", name.text),
          range: name.range(),
        });
      }
    }
  }

  fn undefined(&mut self, symbols: &[Token], references: &[Token]) {
    let symbols = symbols
      .iter()
      .map(|symbol| symbol.text)
      .collect::<HashSet<&str>>();

    for reference in references {
      if !symbols.contains(reference.text) {
        self.diagnostics.push(Diagnostic {
          message: format!("undefined rule or token `{}`", reference.text),
          range: reference.range(),
        });
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn analyze() {
    #[track_caller]
    fn case(source: &str, expected: &[(&str, Range<usize>)]) {
      assert_eq!(
        Analyzer::analyze(&Parser::parse(source).unwrap()),
        expected
          .iter()
          .map(|(message, range)| Diagnostic {
            message: (*message).into(),
            range: range.clone(),
          })
          .collect::<Vec<Diagnostic>>(),
      );
    }

    case(
      "grammar foo; kind bar: hoisted; token bar = /baz/; Qux = Quux: corge:bar @grault(garply);",
      &[],
    );

    case(
      "grammar foo; Bar = baz;",
      &[("undefined rule or token `baz`", 19..22)],
    );

    case(
      "grammar foo; kind bar: hoisted; kind bar: sequential;",
      &[("duplicate definition of `bar`", 37..40)],
    );

    case(
      "grammar foo; token bar = /baz/; trivia bar = /qux/;",
      &[("duplicate definition of `bar`", 39..42)],
    );

    case(
      "grammar foo; token Bar = /baz/; Bar = Bar;",
      &[("duplicate definition of `Bar`", 32..35)],
    );
  }
}
