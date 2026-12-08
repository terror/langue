use super::*;

pub(super) fn run(context: &Context) -> Vec<Diagnostic> {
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
