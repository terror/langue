use super::*;

pub(super) fn run(context: &Context) -> Vec<Diagnostic> {
  context
    .grammar()
    .rules
    .iter()
    .filter(|rule| context.left_recursive(rule))
    .map(|rule| {
      let name = rule.name.text;

      Diagnostic::new(
        format!("rule `{name}` is left-recursive"),
        rule.name.range(),
      )
      .help(format!(
        "use repetition, such as `Item (',' Item)*`, or for an operator, label the alternative and add `@prec`, such as `Add: lhs:{name} '+' rhs:{name} @prec(1, left)`"
      ))
    })
    .collect()
}
