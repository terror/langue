use super::*;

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

pub(super) fn run(context: &Context) -> Vec<Diagnostic> {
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
      .help(help(target))
    })
    .collect()
}
