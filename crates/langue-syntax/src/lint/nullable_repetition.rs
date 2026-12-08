use super::*;

pub(super) fn run(context: &Context) -> Vec<Diagnostic> {
  context
    .grammar()
    .rules
    .iter()
    .flat_map(|rule| context.nullable_repetitions(rule))
    .map(|operator| {
      Diagnostic::new(
        "repeated expression can match empty input",
        operator.range(),
      )
      .help("make the repeated expression match at least one token, such as `x*` instead of `(x?)*`")
    })
    .collect()
}
