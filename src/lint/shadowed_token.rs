use super::*;

define_lint! {
  ShadowedTokenLint {
    severity: Warning,
  }
}

impl ShadowedTokenLint {
  fn run(context: &Context) -> Vec<Diagnostic> {
    let grammar = context.grammar();

    let mut literals = HashSet::new();

    for rule in &grammar.rules {
      rule.walk(&mut |expression| {
        if let Expression::Literal(token) = expression {
          literals.insert(token.unescape());
        }
      });
    }

    grammar
      .tokens
      .iter()
      .filter(|token| {
        !token.annotations.has(AnnotationKind::Contextual)
          && !token.annotations.has(AnnotationKind::Mode)
      })
      .filter(|token| {
        let Ok(hir) = regex_syntax::parse(token.regex.contents()) else {
          return false;
        };

        let sequence = hir::literal::Extractor::new().extract(&hir);

        sequence.is_exact()
          && sequence.literals().is_some_and(|matches| {
            matches.iter().all(|found| {
              std::str::from_utf8(found.as_bytes())
                .is_ok_and(|found| literals.contains(found))
            })
          })
      })
      .map(|token| {
        Diagnostic::new(
          format!("token `{}` is shadowed by literals", token.name.text),
          token.name.range(),
        )
        .help("literals come before tokens, so this token never matches; use the literals instead, or mark the token `@contextual`")
      })
      .collect()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn shadowed() {
    #[track_caller]
    fn case(text: &str) {
      AnalyzerTest::new(text)
        .warning("token `bar` is shadowed by literals", 19..22)
        .help("literals come before tokens, so this token never matches; use the literals instead, or mark the token `@contextual`")
        .run();
    }

    case("grammar foo; token bar = /baz/; Qux = bar | 'baz' 'quux';");
    case("grammar foo; token bar = /baz|qux/; Quux = bar | 'baz' 'qux';");
  }

  #[test]
  fn unshadowed() {
    #[track_caller]
    fn case(text: &str) {
      AnalyzerTest::new(text).run();
    }

    case("grammar foo; token bar = /baz|qux/; Quux = bar | 'baz' 'quux';");
    case("grammar foo; token bar = /baz+/; Qux = bar | 'baz' 'quux';");
    case(
      "grammar foo; token bar = /baz/ @contextual; Qux = bar | 'baz' 'quux';",
    );
    case(
      "grammar foo; mode qux; token bar = /baz/ @mode(qux); Quux = bar | 'baz' 'corge';",
    );
  }
}
