use super::*;

pub(super) fn run(context: &Context) -> Vec<Diagnostic> {
  let lookahead = context.lookahead();

  let end = Sequence::from(TerminalId::END);

  let mut diagnostics = Vec::new();

  for rule in &context.grammar().rules {
    let continuation = lookahead.continuation(rule);

    for alternative in &rule.alternatives {
      lookahead.walk(
        &alternative.expression,
        &continuation,
        &mut |expression, continuation| {
          if let Expression::Eof(token) = expression
            && !continuation.is_empty()
            && !continuation.contains(&end)
          {
            diagnostics.push(Diagnostic::new(
              "`eof` is always followed by more input",
              token.range(),
            ));
          }
        },
      );
    }
  }

  diagnostics
}
