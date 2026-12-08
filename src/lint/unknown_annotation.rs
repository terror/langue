use super::*;

define_lint! {
  UnknownAnnotationLint {
    severity: Error,
  }
}

impl UnknownAnnotationLint {
  fn help(target: AnnotationTarget) -> String {
    let names = AnnotationKind::VARIANTS
      .iter()
      .filter(|kind| kind.target() == target)
      .map(|kind| format!("`@{kind}`"))
      .collect::<Vec<String>>();

    match names.as_slice() {
      [name] => format!("the annotation for {target} is {name}"),
      [rest @ .., last] => {
        format!(
          "annotations for {target} are {} and {last}",
          rest.join(", ")
        )
      }
      [] => format!("{target} has no annotations"),
    }
  }

  fn run(context: &Context) -> Vec<Diagnostic> {
    context
      .grammar()
      .annotations()
      .into_iter()
      .filter(|(_, annotation)| annotation.kind().is_none())
      .map(|(target, annotation)| {
        Diagnostic::new(
          format!("unknown annotation `{}`", annotation.name.text),
          annotation.name.range(),
        )
        .help(Self::help(target))
      })
      .collect()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn known() {
    AnalyzerTest::new(
      "grammar foo; token bar = /baz/ @highlight(keyword); Qux @scope @entry = bar;",
    )
    .run();
  }

  #[test]
  fn rule() {
    AnalyzerTest::new("grammar foo; Bar @baz = 'qux';")
      .error("unknown annotation `baz`", 18..21)
      .help("annotations for a rule are `@entry`, `@inline` and `@scope`")
      .run();
  }

  #[test]
  fn token() {
    AnalyzerTest::new("grammar foo; token bar = /baz/ @qux;")
      .error("unknown annotation `qux`", 32..35)
      .help("annotations for a token are `@contextual`, `@highlight`, `@mode`, `@pop` and `@push`")
      .run();
  }
}
