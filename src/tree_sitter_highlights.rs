use super::*;

pub(crate) struct TreeSitterHighlights<'a, 'src> {
  pub(crate) grammar: &'a Grammar<'src>,
  pub(crate) language: &'a Language,
}

impl TreeSitterHighlights<'_, '_> {
  fn capture(highlight: &str) -> &str {
    match highlight.parse::<StandardHighlight>() {
      Ok(StandardHighlight::Decorator) => "attribute",
      _ => highlight,
    }
  }
}

impl Display for TreeSitterHighlights<'_, '_> {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    let mut patterns = Vec::new();

    for rule in &self.grammar.rules {
      if rule.inline() {
        continue;
      }

      for alternative in &rule.alternatives {
        let node = alternative.node(rule).text;

        alternative.expression.walk(&mut |expression| {
          let Expression::Field { expression, name } = expression else {
            return;
          };

          let Expression::Annotated {
            annotations,
            expression,
          } = &**expression
          else {
            return;
          };

          let Expression::Name(token) = &**expression else {
            return;
          };

          for directive in annotations.directives() {
            if let Directive::Def { kind, .. } = directive {
              let pattern = format!(
                "({node} {}: ({}) @{})",
                name.text, token.text, kind.text
              );

              if !patterns.contains(&pattern) {
                patterns.push(pattern);
              }
            }
          }
        });
      }
    }

    for (kind, pattern) in &self.language.patterns {
      let Some(highlight) = self.language.highlights.name(*kind) else {
        continue;
      };

      let highlight = Self::capture(highlight);

      patterns.push(match pattern {
        Pattern::Literal(text) => format!("{} @{highlight}", quote(text, '"')),
        Pattern::Regex(_) => {
          format!("({}) @{highlight}", self.language.name(*kind))
        }
      });
    }

    for pattern in patterns {
      writeln!(f, "{pattern}")?;
    }

    Ok(())
  }
}
