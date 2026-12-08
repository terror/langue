use super::*;

pub(super) fn run(context: &Context) -> Vec<Diagnostic> {
  let grammar = context.grammar();

  let modes = iter::once(DEFAULT_MODE)
    .chain(grammar.modes.iter().map(|mode| mode.name.text))
    .collect::<HashSet<&str>>();

  grammar
    .annotations()
    .into_iter()
    .filter_map(|(_, annotation)| annotation.directive())
    .flat_map(Directive::modes)
    .filter(|mode| !modes.contains(mode.text))
    .map(|mode| {
      Diagnostic::new(format!("undefined mode `{}`", mode.text), mode.range())
    })
    .collect()
}
