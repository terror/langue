use super::*;

pub(super) fn run(context: &Context) -> Vec<Diagnostic> {
  let mut diagnostics = Vec::new();

  let mut literals = HashMap::new();

  for rule in &context.grammar().rules {
    rule.walk(&mut |expression| {
      let Expression::Literal(token) = expression else {
        return;
      };

      let text = token.unescape();

      if text.is_empty() {
        diagnostics.push(Diagnostic::new("empty literal", token.range()));
        return;
      }

      let first = literals.entry(text).or_insert(*token);

      if first.text != token.text {
        diagnostics.push(Diagnostic::new(
          format!("literal `{}` is equivalent to `{}`", token.text, first.text),
          token.range(),
        ));
      }
    });
  }

  diagnostics
}
