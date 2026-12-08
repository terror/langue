use super::*;

define_lint! {
  InvalidAnnotationArgumentsLint {
    severity: Error,
  }
}

impl InvalidAnnotationArgumentsLint {
  fn run(context: &Context) -> Vec<Diagnostic> {
    context
      .grammar()
      .annotations()
      .into_iter()
      .filter_map(|(_, annotation)| {
        let kind = annotation.kind()?;

        annotation
          .directive()
          .is_none()
          .then(|| Diagnostic::new(kind.usage(), annotation.name.range()))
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
      "`@def` expects a kind and optionally `outer` or `members`",
      63..66,
    );

    case(
      "grammar foo; kind bar: hoisted; token baz = /qux/; Quux = baz @def(bar | bar);",
      "`@def` expects a kind and optionally `outer` or `members`",
      63..66,
    );

    case(
      "grammar foo; kind bar: hoisted; token baz = /qux/; Quux = baz @ref(bar, bar);",
      "`@ref` expects kinds separated by `|` and optionally `member`",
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
      "grammar foo; kind bar: hoisted @export(baz);",
      "`@export` takes no arguments",
      32..38,
    );

    case(
      "grammar foo; kind bar: hoisted @unused(baz);",
      "`@unused` takes no arguments",
      32..38,
    );

    case(
      "grammar foo; Bar @entry(baz) = 'qux';",
      "`@entry` takes no arguments",
      18..23,
    );

    case(
      "grammar foo; Bar = Baz: Bar '+' Bar @prec(left) | 'qux';",
      "`@prec` expects a precedence and `left`, `right`, `prefix` or `postfix`",
      37..41,
    );
  }

  #[test]
  fn valid() {
    AnalyzerTest::new(
      "grammar foo; kind bar: hoisted; token baz = /qux/ @highlight(keyword); Quux @scope = baz @def(bar, outer) baz @def(bar, members) baz @ref(bar | bar) baz @ref(bar, member);",
    )
    .run();
  }
}
