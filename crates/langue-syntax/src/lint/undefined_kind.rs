use super::*;

pub(super) fn run(context: &Context) -> Vec<Diagnostic> {
  let grammar = context.grammar();

  let kinds = grammar
    .kinds
    .iter()
    .map(|kind| kind.name.text)
    .collect::<HashSet<&str>>();

  grammar
    .annotations()
    .into_iter()
    .filter_map(|(_, annotation)| annotation.directive())
    .flat_map(Directive::kinds)
    .filter(|kind| !kinds.contains(kind.text))
    .map(|kind| {
      let name = kind.text;

      Diagnostic::new(format!("undefined kind `{name}`"), kind.range())
        .help(format!(
          "declare it, such as `kind {name}: sequential;` or `kind {name}: hoisted;`"
        ))
    })
    .collect()
}
