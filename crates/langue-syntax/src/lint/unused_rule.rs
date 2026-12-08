use super::*;

pub(super) fn run(context: &Context) -> Vec<Diagnostic> {
  let grammar = context.grammar();

  let rules = &grammar.rules;

  let Some(entry) = grammar.entry() else {
    return Vec::new();
  };

  let mut reachable = HashSet::from([entry.name.text]);

  let mut stack = vec![entry];

  while let Some(rule) = stack.pop() {
    for reference in rule.references() {
      if let Some(referenced) = context.rule(reference.text)
        && reachable.insert(reference.text)
      {
        stack.push(referenced);
      }
    }
  }

  rules
    .iter()
    .filter(|rule| !reachable.contains(rule.name.text))
    .map(|rule| {
      Diagnostic::new(
        format!("unused rule `{}`", rule.name.text),
        rule.name.range(),
      )
    })
    .collect()
}
