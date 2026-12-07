use super::*;

pub(crate) struct TreeSitterHighlights<'a, 'src> {
  pub(crate) grammar: &'a Grammar<'src>,
  pub(crate) language: &'a Language,
}

impl Display for TreeSitterHighlights<'_, '_> {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    let mut patterns = Vec::new();

    for rule in &self.grammar.rules {
      if rule.annotations.has(AnnotationKind::Inline) {
        continue;
      }

      for alternative in &rule.alternatives {
        let node = alternative.label.unwrap_or(rule.name).text;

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

          let Expression::Atom(token) = &**expression else {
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

      patterns.push(match pattern {
        Pattern::Literal(text) => {
          let mut literal = String::new();

          for character in text.chars() {
            if matches!(character, '"' | '\\') {
              literal.push('\\');
            }

            literal.push(character);
          }

          format!("\"{literal}\" @{highlight}")
        }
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
