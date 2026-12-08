use super::*;

pub(super) fn run(context: &Context) -> Vec<Diagnostic> {
  let symbols = context
    .symbols()
    .iter()
    .map(|symbol| symbol.text)
    .collect::<HashSet<&str>>();

  context
    .grammar()
    .rules
    .iter()
    .flat_map(Rule::references)
    .filter(|reference| !symbols.contains(reference.text))
    .map(|reference| {
      let name = reference.text;

      Diagnostic::new(
        format!("undefined rule or token `{name}`"),
        reference.range(),
      )
      .help(format!(
        "define a rule, such as `{name} = 'foo';`, or a token, such as `token {name} = /foo/;`"
      ))
    })
    .collect()
}
