use super::*;

define_lint! {
  LazyRepetitionLint {
    severity: Warning,
  }
}

impl LazyRepetitionLint {
  fn lazy(hir: &hir::Hir) -> bool {
    match hir.kind() {
      hir::HirKind::Alternation(hirs) | hir::HirKind::Concat(hirs) => {
        hirs.iter().any(Self::lazy)
      }
      hir::HirKind::Capture(capture) => Self::lazy(&capture.sub),
      hir::HirKind::Class(_)
      | hir::HirKind::Empty
      | hir::HirKind::Literal(_)
      | hir::HirKind::Look(_) => false,
      hir::HirKind::Repetition(repetition) => {
        !repetition.greedy || Self::lazy(&repetition.sub)
      }
    }
  }

  fn run(context: &Context) -> Vec<Diagnostic> {
    context
      .grammar()
      .tokens
      .iter()
      .filter(|token| {
        regex_syntax::parse(token.regex.contents())
          .is_ok_and(|hir| Self::lazy(&hir))
      })
      .map(|token| {
        Diagnostic::new(
          "lazy quantifier has no effect because tokens match the longest text",
          token.regex.range(),
        )
      })
      .collect()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn lazy() {
    #[track_caller]
    fn case(regex: &str) {
      AnalyzerTest::new(&format!(
        "grammar foo; token bar = /{regex}/; Qux = bar;"
      ))
      .warning(
        "lazy quantifier has no effect because tokens match the longest text",
        25..27 + regex.len(),
      )
      .run();
    }

    case("baz+?");
    case("(baz+?)+");
  }

  #[test]
  fn greedy() {
    AnalyzerTest::new("grammar foo; token bar = /baz+/; Qux = bar;").run();
  }
}
