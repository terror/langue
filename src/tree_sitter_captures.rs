use super::*;

pub(crate) struct TreeSitterCaptures<'src> {
  occurrences: Vec<TreeSitterOccurrence<'src>>,
}

impl<'src> TreeSitterCaptures<'src> {
  pub(crate) fn captures(
    &self,
    name: impl Fn(&Directive<'src>) -> Option<String>,
  ) -> Vec<(TreeSitterPattern<'src>, String)> {
    let mut keys = Vec::new();

    for occurrence in &self.occurrences {
      let key = (occurrence.node, occurrence.token);

      if !keys.contains(&key) {
        keys.push(key);
      }
    }

    let mut captures = Vec::new();

    for (node, token) in keys {
      let occurrences = self
        .occurrences
        .iter()
        .filter(|occurrence| {
          occurrence.node == node && occurrence.token == token
        })
        .collect::<Vec<&TreeSitterOccurrence>>();

      let unfielded = occurrences
        .iter()
        .any(|occurrence| occurrence.fields.is_empty());

      if unfielded && let Some(name) = Self::name(&occurrences, &name) {
        captures.push((
          TreeSitterPattern {
            field: None,
            node,
            token,
          },
          name,
        ));

        continue;
      }

      let mut fields = Vec::new();

      for field in occurrences.iter().flat_map(|occurrence| &occurrence.fields)
      {
        if !fields.contains(field) {
          fields.push(*field);
        }
      }

      for field in fields {
        let occurrences = occurrences
          .iter()
          .filter(|occurrence| occurrence.fields.contains(&field))
          .copied()
          .collect::<Vec<&TreeSitterOccurrence>>();

        if let Some(name) = Self::name(&occurrences, &name) {
          captures.push((
            TreeSitterPattern {
              field: Some(field),
              node,
              token,
            },
            name,
          ));
        }
      }
    }

    captures
  }

  fn name(
    occurrences: &[&TreeSitterOccurrence<'src>],
    name: &impl Fn(&Directive<'src>) -> Option<String>,
  ) -> Option<String> {
    let names = occurrences
      .iter()
      .map(|occurrence| occurrence.directive.as_ref().and_then(name))
      .collect::<Vec<Option<String>>>();

    let first = names.first().cloned().flatten()?;

    names
      .iter()
      .all(|other| other.as_ref() == Some(&first))
      .then_some(first)
  }

  pub(crate) fn new(context: &Context<'_, 'src>) -> Self {
    let mut captures = Self {
      occurrences: Vec::new(),
    };

    for rule in &context.grammar().rules {
      for alternative in &rule.alternatives {
        if rule.inline() && alternative.label.is_none() {
          continue;
        }

        captures.walk(
          context,
          alternative.node(rule).text,
          &alternative.expression,
          &[],
          None,
          &[],
        );
      }
    }

    captures
  }

  fn walk(
    &mut self,
    context: &Context<'_, 'src>,
    node: &'src str,
    expression: &Expression<'src>,
    fields: &[&'src str],
    directive: Option<Directive<'src>>,
    inlined: &[&'src str],
  ) {
    match expression {
      Expression::Annotated {
        annotations,
        expression,
      } => {
        let directive = annotations.directives().find(|directive| {
          matches!(
            directive,
            Directive::Def { .. } | Directive::Import | Directive::Ref { .. }
          )
        });

        self.walk(context, node, expression, fields, directive, inlined);
      }
      Expression::Choice(expressions) | Expression::Sequence(expressions) => {
        for expression in expressions {
          self.walk(context, node, expression, fields, None, inlined);
        }
      }
      Expression::Eof(_) | Expression::Literal(_) => {}
      Expression::Field { expression, name } => {
        let fields = [fields, &[name.text]].concat();
        self.walk(context, node, expression, &fields, directive, inlined);
      }
      Expression::Name(token) => match context.rule(token.text) {
        Some(rule) => {
          if !rule.inline() || inlined.contains(&rule.name.text) {
            return;
          }

          let inlined = [inlined, &[rule.name.text]].concat();

          for alternative in &rule.alternatives {
            if alternative.label.is_none() {
              self.walk(
                context,
                node,
                &alternative.expression,
                fields,
                None,
                &inlined,
              );
            }
          }
        }
        None => self.occurrences.push(TreeSitterOccurrence {
          directive,
          fields: fields.to_vec(),
          node,
          token: token.text,
        }),
      },
      Expression::Repetition { expression, .. } => {
        self.walk(context, node, expression, fields, None, inlined);
      }
    }
  }
}
