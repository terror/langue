use super::*;

define_lint! {
  InvalidAnnotationArgumentsLint {
    severity: Error,
  }
}

impl InvalidAnnotationArgumentsLint {
  fn run(context: &Context) -> Vec<Diagnostic> {
    let name = |argument: &[Token]| matches!(argument, [atom] if atom.kind == TokenKind::Ident);

    context
      .grammar()
      .annotations()
      .into_iter()
      .filter_map(|(_, annotation)| {
        let arguments = annotation.arguments.as_slice();

        let message = match annotation.kind()? {
          AnnotationKind::Def => (!match arguments {
            [kind] => name(kind),
            [kind, outer] => {
              name(kind)
                && matches!(
                  outer.as_slice(),
                  [outer] if outer.keyword() == Some("outer")
                )
            }
            _ => false,
          })
          .then_some("`@def` expects a kind and optionally `outer`"),
          AnnotationKind::Entry => {
            (!arguments.is_empty()).then_some("`@entry` takes no arguments")
          }
          AnnotationKind::Highlight => {
            (!matches!(arguments, [highlight] if name(highlight)))
              .then_some("`@highlight` expects a highlight name")
          }
          AnnotationKind::Ref => (!matches!(
            arguments,
            [kinds] if kinds.iter().all(|kind| kind.kind == TokenKind::Ident)
          ))
          .then_some("`@ref` expects kinds separated by `|`"),
          AnnotationKind::Scope => {
            (!arguments.is_empty()).then_some("`@scope` takes no arguments")
          }
          AnnotationKind::Prec => None,
        }?;

        Some(Diagnostic::new(message, annotation.name.range()))
      })
      .collect()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn invalid() {
    #[track_caller]
    fn case(text: &str, message: &str, range: Range<usize>) {
      AnalyzerTest::new(text).error(message, range).run();
    }

    case(
      "grammar foo; kind bar: hoisted; token baz = /qux/; Quux = baz @def(bar, inner);",
      "`@def` expects a kind and optionally `outer`",
      63..66,
    );

    case(
      "grammar foo; kind bar: hoisted; token baz = /qux/; Quux = baz @def(bar | bar);",
      "`@def` expects a kind and optionally `outer`",
      63..66,
    );

    case(
      "grammar foo; kind bar: hoisted; token baz = /qux/; Quux = baz @ref(bar, bar);",
      "`@ref` expects kinds separated by `|`",
      63..66,
    );

    case(
      "grammar foo; token bar = /baz/ @highlight(qux | quux);",
      "`@highlight` expects a highlight name",
      32..41,
    );

    case(
      "grammar foo; Bar @scope(baz) = 'qux';",
      "`@scope` takes no arguments",
      18..23,
    );

    case(
      "grammar foo; Bar @entry(baz) = 'qux';",
      "`@entry` takes no arguments",
      18..23,
    );
  }

  #[test]
  fn valid() {
    AnalyzerTest::new(
      "grammar foo; kind bar: hoisted; token baz = /qux/ @highlight(keyword); Quux @scope = baz @def(bar, outer) baz @ref(bar | bar);",
    )
    .run();
  }
}
