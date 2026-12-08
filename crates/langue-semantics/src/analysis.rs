use super::*;

#[derive(Debug, PartialEq)]
pub struct Analysis {
  pub diagnostics: Vec<Diagnostic>,
  pub highlights: Vec<Highlight>,
  pub parse: Parse,
}

impl Analysis {
  fn highlights(
    language: &Language,
    tokens: Vec<(Range<usize>, SyntaxKind)>,
    index: &Index,
  ) -> Vec<Highlight> {
    let kinds = index.kinds(|_| None);

    let mut highlights = Vec::new();

    for (range, kind) in
      tokens.into_iter().filter(|(range, _)| !range.is_empty())
    {
      let name = match kinds.get(&range.start) {
        Some((kind, _)) => Some(language.kinds[*kind].name.as_str()),
        None => language.highlights.name(kind),
      };

      if let Some(name) = name {
        highlights.push(Highlight {
          name: name.into(),
          range,
        });
      }
    }

    highlights
  }

  #[must_use]
  pub fn new(language: &Language, text: &str) -> Self {
    Self::with_hooks(language, text, &())
  }

  #[must_use]
  pub fn with_hooks(
    language: &Language,
    text: &str,
    hooks: &dyn Hooks,
  ) -> Self {
    let parse = language.parse(text);

    let mut tokens = Vec::new();

    let semantics = Semantics::index(language, &parse, |token| {
      tokens.push((Range::<usize>::from(token.text_range()), token.kind()));
    });

    let mut diagnostics = semantics.diagnostics();

    hooks.validate(&semantics, &mut diagnostics);

    let highlights = Self::highlights(language, tokens, &semantics.index);

    Self {
      diagnostics,
      highlights,
      parse,
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn analyze() {
    let language = r"
      grammar foo;
      kind bar: hoisted;
      token name = /[a-z]+/;
      trivia space = /\s+/;
      Items = (Def | Use)*;
      Def = 'def' name @def(bar);
      Use = 'use' name @ref(bar);
    "
    .parse::<Language>()
    .unwrap();

    let analysis = Analysis::new(&language, "def a use b");

    assert_eq!(
      analysis.diagnostics,
      vec![Diagnostic::new("undefined bar `b`", 10..11).code("undefined_name")],
    );

    assert_eq!(
      analysis.highlights,
      vec![
        Highlight {
          name: "keyword".into(),
          range: 0..3,
        },
        Highlight {
          name: "bar".into(),
          range: 4..5,
        },
        Highlight {
          name: "keyword".into(),
          range: 6..9,
        },
      ],
    );
  }

  #[test]
  fn with_hooks() {
    struct Foo;

    impl Hooks for Foo {
      fn validate(
        &self,
        semantics: &Semantics,
        diagnostics: &mut Vec<Diagnostic>,
      ) {
        diagnostics
          .push(Diagnostic::warning(semantics.root().to_string(), 0..1));
      }
    }

    let language = r"grammar foo; token bar = /[a-z]+/; Baz = bar;"
      .parse::<Language>()
      .unwrap();

    assert_eq!(
      Analysis::with_hooks(&language, "qux", &Foo).diagnostics,
      vec![Diagnostic::warning("qux", 0..1)],
    );
  }

  #[test]
  fn layout() {
    let language = r"
      grammar foo;
      kind bar: hoisted;
      layout baz: indent;
      layout qux: dedent;
      token name = /[a-z]+/;
      trivia space = /\s+/;
      Items = (name @def(bar) | baz | qux)*;
    "
    .parse::<Language>()
    .unwrap();

    let analysis = Analysis::new(&language, "a\n  b");

    assert_eq!(analysis.diagnostics, Vec::new());

    assert_eq!(
      analysis.highlights,
      vec![
        Highlight {
          name: "bar".into(),
          range: 0..1,
        },
        Highlight {
          name: "bar".into(),
          range: 4..5,
        },
      ],
    );
  }
}
