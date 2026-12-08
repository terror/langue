use super::*;

define_lint! {
  UnqualifiedMemberLint {
    severity: Error,
  }
}

impl UnqualifiedMemberLint {
  fn leading<'src>(
    expression: &Expression<'src>,
    nullable: &HashSet<&str>,
  ) -> Vec<Token<'src>> {
    match expression {
      Expression::Annotated { expression, .. }
      | Expression::Field { expression, .. }
      | Expression::Repetition { expression, .. } => {
        Self::leading(expression, nullable)
      }
      Expression::Eof(_) | Expression::Literal(_) => Vec::new(),
      Expression::Name(token) => vec![*token],
      Expression::Choice(expressions) => expressions
        .iter()
        .flat_map(|expression| Self::leading(expression, nullable))
        .collect(),
      Expression::Sequence(expressions) => {
        let mut leading = Vec::new();

        for expression in expressions {
          leading.extend(Self::leading(expression, nullable));

          if !expression.nullable(nullable)
            && !matches!(expression, Expression::Literal(_))
          {
            break;
          }
        }

        leading
      }
    }
  }

  fn run(context: &Context) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();

    for rule in &context.grammar().rules {
      if rule.inline() {
        continue;
      }

      for alternative in &rule.alternatives {
        let leading =
          Self::leading(&alternative.expression, context.nullable())
            .into_iter()
            .map(|token| token.offset)
            .collect::<HashSet<usize>>();

        alternative.expression.walk(&mut |expression| {
          let Expression::Annotated {
            annotations,
            expression,
          } = expression
          else {
            return;
          };

          let Some(reference) = expression.reference() else {
            return;
          };

          if !leading.contains(&reference.offset) {
            return;
          }

          for directive in annotations.directives() {
            if let Directive::Ref {
              member: Some(member),
              ..
            } = directive
            {
              diagnostics.push(Diagnostic::new(
                "`member` reference has nothing before it to qualify it",
                member.range(),
              ));
            }
          }
        });
      }
    }

    diagnostics
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn qualified() {
    AnalyzerTest::new(
      "grammar foo; kind bar: hoisted; token baz = /qux/; Quux @scope = baz @def(bar, members) baz? '.' baz @ref(bar, member);",
    )
    .run();
  }

  #[test]
  fn unqualified() {
    AnalyzerTest::new(
      "grammar foo; kind bar: hoisted; token baz = /qux/; Quux @scope = baz @def(bar, members) | baz? '.' baz @ref(bar, member);",
    )
    .error("`member` reference has nothing before it to qualify it", 113..119)
    .run();
  }
}
