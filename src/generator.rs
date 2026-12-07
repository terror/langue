use super::*;

pub(crate) struct Generator<'a, 'src> {
  language: &'a Language,
  rules: HashMap<&'src str, &'a Rule<'src>>,
}

impl<'a, 'src> Generator<'a, 'src> {
  fn declaration(
    &self,
    rule: &Rule<'src>,
  ) -> Result<Option<Declaration<'src>>, Diagnostic> {
    let name = rule.name.text;

    if rule.annotations.has(AnnotationKind::Inline) {
      return Ok(self.variants(rule).map(
        |variants| match variants.as_slice() {
          [target] => Declaration::Alias { name, target },
          _ => self.enumeration(name, variants),
        },
      ));
    }

    let labels = Self::labels(rule);

    if labels.is_empty() {
      Ok(Some(self.structure(name)))
    } else if rule
      .alternatives
      .iter()
      .all(|alternative| alternative.label.is_some())
    {
      Ok(Some(self.enumeration(name, labels)))
    } else {
      Err(Diagnostic::new(
        format!(
          "cannot generate `{name}`: rule mixes labeled and unlabeled alternatives",
        ),
        rule.name.range(),
      ))
    }
  }

  fn enumeration(
    &self,
    name: &'src str,
    mut variants: Vec<&'src str>,
  ) -> Declaration<'src> {
    variants.sort_unstable();

    Declaration::Enumeration {
      name,
      variants: variants
        .into_iter()
        .map(|variant| (variant, self.leaves(variant)))
        .collect(),
    }
  }

  pub(crate) fn generate(
    grammar: &'a Grammar<'src>,
    language: &'a Language,
  ) -> Result<String, Vec<Diagnostic>> {
    let generator = Self {
      language,
      rules: grammar
        .rules
        .iter()
        .map(|rule| (rule.name.text, rule))
        .collect(),
    };

    let mut declarations = vec![Declaration::Tokens(
      grammar
        .tokens
        .iter()
        .map(|token| (token.name.text, generator.kind(token.name.text)))
        .collect(),
    )];

    let mut errors = Vec::new();

    let mut structures = HashSet::new();

    for rule in &grammar.rules {
      match generator.declaration(rule) {
        Ok(declaration) => declarations.extend(declaration),
        Err(error) => errors.push(error),
      }

      for label in Self::labels(rule) {
        if structures.insert(label) {
          declarations.push(generator.structure(label));
        }
      }
    }

    if errors.is_empty() {
      Ok(
        declarations
          .iter()
          .map(ToString::to_string)
          .collect::<String>(),
      )
    } else {
      Err(errors)
    }
  }

  fn kind(&self, name: &str) -> SyntaxKind {
    self.language.kind(name).unwrap()
  }

  fn labels(rule: &Rule<'src>) -> Vec<&'src str> {
    let mut labels = Vec::new();

    for alternative in &rule.alternatives {
      if let Some(label) = alternative.label
        && !labels.contains(&label.text)
      {
        labels.push(label.text);
      }
    }

    labels
  }

  fn leaves(&self, name: &'src str) -> Vec<&'src str> {
    let Some(rule) = self.rules.get(name) else {
      return vec![name];
    };

    if rule.annotations.has(AnnotationKind::Inline) {
      self
        .variants(rule)
        .unwrap_or_default()
        .into_iter()
        .flat_map(|variant| self.leaves(variant))
        .collect()
    } else if rule
      .alternatives
      .iter()
      .all(|alternative| alternative.label.is_some())
    {
      Self::labels(rule)
    } else {
      vec![name]
    }
  }

  fn structure(&self, name: &'src str) -> Declaration<'src> {
    Declaration::Structure {
      kind: self.kind(name),
      name,
    }
  }

  fn variants(&self, rule: &Rule<'src>) -> Option<Vec<&'src str>> {
    let mut variants = Vec::new();

    for alternative in &rule.alternatives {
      let Expression::Atom(token) = &alternative.expression else {
        return None;
      };

      if alternative.label.is_some() {
        return None;
      }

      if self.rules.contains_key(token.text) && !variants.contains(&token.text)
      {
        variants.push(token.text);
      }
    }

    Some(variants)
  }
}
