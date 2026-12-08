use super::*;

const BRACKETS: [&str; 3] = ["(", "[", "{"];

pub(crate) struct TreeSitterFolds<'a, 'src> {
  pub(crate) context: &'a Context<'a, 'src>,
}

impl<'src> TreeSitterFolds<'_, 'src> {
  fn firsts(
    &self,
    expression: &Expression<'src>,
    inlined: &[&'src str],
  ) -> Vec<Option<String>> {
    match expression {
      Expression::Annotated { expression, .. }
      | Expression::Field { expression, .. }
      | Expression::Repetition { expression, .. } => {
        self.firsts(expression, inlined)
      }
      Expression::Choice(expressions) => expressions
        .iter()
        .flat_map(|expression| self.firsts(expression, inlined))
        .collect(),
      Expression::Eof(_) => Vec::new(),
      Expression::Literal(token) => vec![Some(token.unescape())],
      Expression::Name(token) => {
        let Some(rule) = self.context.rule(token.text) else {
          return vec![None];
        };

        if !rule.inline() || inlined.contains(&rule.name.text) {
          return vec![None];
        }

        let inlined = [inlined, &[rule.name.text]].concat();

        let mut firsts = Vec::new();

        for alternative in &rule.alternatives {
          if alternative.label.is_some() {
            firsts.push(None);
          } else {
            firsts.extend(self.firsts(&alternative.expression, &inlined));
          }
        }

        firsts
      }
      Expression::Sequence(expressions) => {
        let mut firsts = Vec::new();

        for expression in expressions {
          firsts.extend(self.firsts(expression, inlined));

          if !expression.nullable(self.context.nullable()) {
            break;
          }
        }

        firsts
      }
    }
  }
}

impl Display for TreeSitterFolds<'_, '_> {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    let grammar = self.context.grammar();

    let scopes = TreeSitterGrammar::scopes(grammar);

    for scope in &scopes {
      writeln!(f, "({scope}) @fold")?;
    }

    let mut nodes = Vec::<(&str, Vec<Option<String>>)>::new();

    for rule in &grammar.rules {
      for alternative in &rule.alternatives {
        if rule.inline() && alternative.label.is_none() {
          continue;
        }

        let node = alternative.node(rule).text;

        let firsts = self.firsts(&alternative.expression, &[]);

        match nodes.iter_mut().find(|(other, _)| *other == node) {
          Some((_, existing)) => existing.extend(firsts),
          None => nodes.push((node, firsts)),
        }
      }
    }

    for (node, firsts) in nodes {
      if scopes.contains(&node) {
        continue;
      }

      let mut brackets = Vec::new();

      for first in firsts.iter().flatten() {
        if BRACKETS.contains(&first.as_str()) && !brackets.contains(&first) {
          brackets.push(first);
        }
      }

      if brackets.is_empty() {
        continue;
      }

      let bracketed = firsts.iter().all(|first| {
        first
          .as_deref()
          .is_some_and(|first| BRACKETS.contains(&first))
      });

      if bracketed {
        writeln!(f, "({node}) @fold")?;
        continue;
      }

      for bracket in brackets {
        writeln!(f, "({node} . \"{bracket}\") @fold")?;
      }
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn inline() {
    let grammar = Parser::parse(
      "grammar foo; token bar = /bar/; Baz = Qux '(' ')'; Qux @inline = bar?;",
    )
    .unwrap();

    assert_eq!(
      TreeSitterFolds {
        context: &Context::new(&grammar),
      }
      .to_string(),
      "(Baz . \"(\") @fold\n",
    );
  }
}
