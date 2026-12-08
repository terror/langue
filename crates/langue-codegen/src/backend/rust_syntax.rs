use super::*;

const RESERVED: &[&str] = &[
  "abstract",
  "as",
  "assert",
  "assert_eq",
  "assert_ne",
  "async",
  "await",
  "become",
  "box",
  "break",
  "cfg",
  "column",
  "compile_error",
  "concat",
  "const",
  "continue",
  "crate",
  "dbg",
  "debug_assert",
  "do",
  "dyn",
  "else",
  "enum",
  "env",
  "eprint",
  "eprintln",
  "extern",
  "false",
  "file",
  "final",
  "fn",
  "for",
  "format",
  "format_args",
  "gen",
  "if",
  "impl",
  "in",
  "include",
  "include_bytes",
  "include_str",
  "let",
  "line",
  "loop",
  "macro",
  "match",
  "matches",
  "mod",
  "module_path",
  "move",
  "mut",
  "option_env",
  "override",
  "panic",
  "print",
  "println",
  "priv",
  "pub",
  "ref",
  "return",
  "self",
  "static",
  "stringify",
  "struct",
  "super",
  "todo",
  "trait",
  "true",
  "try",
  "type",
  "typeof",
  "unimplemented",
  "unreachable",
  "unsafe",
  "unsized",
  "use",
  "vec",
  "virtual",
  "where",
  "while",
  "write",
  "writeln",
  "yield",
];

pub(crate) struct RustSyntax<'a, 'src> {
  context: &'a Context<'a, 'src>,
  language: &'a Language,
}

impl<'a, 'src> RustSyntax<'a, 'src> {
  fn accessors(&self, name: &str) -> Vec<RustAccessor<'src>> {
    let mut fields = RustAccessors::default();

    let mut unnamed = RustAccessors::default();

    for alternative in self.context.grammar().rules.iter().flat_map(|rule| {
      rule
        .alternatives
        .iter()
        .filter(move |alternative| alternative.node(rule).text == name)
    }) {
      let (alternative_fields, alternative_unnamed) =
        self.alternative_accessors(alternative);

      fields.merge(alternative_fields);

      unnamed.merge(alternative_unnamed);
    }

    let mut names =
      ["cast", "crate", "quote", "self", "Self", "super", "syntax"]
        .into_iter()
        .map(String::from)
        .collect::<HashSet<String>>();

    let mut accessors = Vec::new();

    for accessor in fields.into_accessors() {
      if names.insert(accessor.name.clone()) {
        accessors.push(accessor);
      }
    }

    for mut accessor in unnamed.into_accessors() {
      accessor.name = Self::method(&accessor.name, accessor.many);

      if names.insert(accessor.name.clone()) {
        accessors.push(accessor);
      }
    }

    accessors
  }

  fn alternative_accessors(
    &self,
    alternative: &Alternative<'src>,
  ) -> (RustAccessors<'src>, RustAccessors<'src>) {
    let mut targets = Vec::new();

    Self::targets(&alternative.expression, &mut targets);

    let mut fields = RustAccessors::default();

    let mut unnamed = RustAccessors::default();

    for (field, target, inner) in targets {
      let (key, accessors) = match field {
        Some(field) => (field, &mut fields),
        None => match inner {
          Expression::Name(token) => (token.text, &mut unnamed),
          _ => continue,
        },
      };

      let accessor = self.child(inner).and_then(|(child, many)| {
        let kinds = self.kinds(&child);

        match self.position(&alternative.expression, target, &kinds) {
          RustPosition::Found {
            index: Some(index),
            many: repeated,
          } => Some(RustAccessor {
            child,
            index,
            many: many || repeated,
            name: key.into(),
          }),
          _ => None,
        }
      });

      accessors.insert(key, accessor, RustAccessor::repeat);
    }

    (fields, unnamed)
  }

  pub(crate) fn artifacts(
    compilation: &Compilation,
  ) -> CompileResult<Vec<Artifact>> {
    Ok(vec![Artifact::new(
      "syntax.rs",
      RustSyntax::generate(
        compilation.context,
        compilation.language,
        compilation.source,
        compilation.messages,
      )?,
    )])
  }

  fn child(
    &self,
    expression: &Expression<'src>,
  ) -> Option<(RustChild<'src>, bool)> {
    match expression {
      Expression::Annotated { expression, .. } => self.child(expression),
      Expression::Literal(token) | Expression::Name(token) => {
        match self.context.rule(token.text) {
          Some(rule) => self
            .typed(rule)
            .then_some((RustChild::Node(token.text), false)),
          None => Some((RustChild::Tokens(vec![self.kind(token.text)]), false)),
        }
      }
      Expression::Choice(expressions) => {
        let mut kinds = Vec::new();

        for expression in expressions {
          match expression {
            Expression::Literal(token) | Expression::Name(token)
              if self.context.rule(token.text).is_none() =>
            {
              kinds.push(self.kind(token.text));
            }
            _ => return None,
          }
        }

        kinds.sort_unstable();
        kinds.dedup();

        Some((RustChild::Tokens(kinds), false))
      }
      Expression::Repetition {
        expression,
        operator,
      } => {
        let (child, many) = self.child(expression)?;
        Some((child, many || operator.kind != TokenKind::Question))
      }
      Expression::Eof(_)
      | Expression::Field { .. }
      | Expression::Sequence(_) => None,
    }
  }

  fn construction(
    &self,
    expression: &Expression<'src>,
  ) -> Option<RustConstructor<'src>> {
    let mut parts = Vec::new();

    let mut elements =
      Self::unannotated(expression).elements().iter().peekable();

    while let Some(element) = elements.next() {
      let element = Self::unannotated(element);

      if let Expression::Field {
        expression: inner,
        name,
      } = element
        && let Expression::Repetition {
          expression: item,
          operator,
        } = Self::unannotated(inner)
      {
        let parameter = RustParameter {
          name: name.text.to_owned(),
          ..self.parameter(item, false)?
        };

        parts.push(if operator.kind == TokenKind::Question {
          RustPart::Optional {
            after: Vec::new(),
            before: Vec::new(),
            parameter,
          }
        } else {
          RustPart::Repeated {
            parameter,
            separator: None,
          }
        });

        continue;
      }

      if let Some(parameter) = self.parameter(element, false) {
        let separator = elements
          .peek()
          .and_then(|next| self.separator(element, next));

        if separator.is_some() {
          elements.next();

          parts.push(RustPart::Repeated {
            parameter: self.parameter(element, true)?,
            separator,
          });
        } else {
          parts.push(RustPart::Required(parameter));
        }

        continue;
      }

      let Expression::Repetition {
        expression: inner,
        operator,
      } = element
      else {
        let Expression::Literal(token) = element else {
          return None;
        };

        parts.push(RustPart::Literal(token.unescape()));

        continue;
      };

      parts.extend(self.repetition(inner, operator.kind)?);
    }

    let mut names = HashSet::new();

    for part in &parts {
      let (RustPart::Optional { parameter, .. }
      | RustPart::Repeated { parameter, .. }
      | RustPart::Required(parameter)) = part
      else {
        continue;
      };

      if RESERVED.contains(&parameter.name.as_str())
        || ["build", "finish", "new"].contains(&parameter.name.as_str())
        || !names.insert(parameter.name.as_str())
      {
        return None;
      }
    }

    Some(RustConstructor { parts })
  }

  fn constructor(&self, name: &str) -> Option<RustConstructor<'src>> {
    let mut constructors = self
      .context
      .grammar()
      .rules
      .iter()
      .flat_map(|rule| {
        rule
          .alternatives
          .iter()
          .filter(move |alternative| alternative.node(rule).text == name)
      })
      .map(|alternative| self.construction(&alternative.expression));

    let first = constructors.next()??;

    constructors
      .all(|constructor| constructor.as_ref() == Some(&first))
      .then_some(first)
  }

  fn declaration(
    &self,
    rule: &Rule<'src>,
  ) -> Result<Option<RustDeclaration<'src>>, Box<Diagnostic>> {
    let name = rule.name.text;

    if rule.inline() {
      return Ok(self.variants(rule).and_then(|variants| {
        match variants.as_slice() {
          [] => None,
          [target] => Some(RustDeclaration::Alias { name, target }),
          _ => Some(self.enumeration(name, variants)),
        }
      }));
    }

    let labels = rule.labels();

    if labels.is_empty() {
      Ok(Some(self.structure(name)))
    } else if rule.labeled() {
      Ok(Some(self.enumeration(name, labels)))
    } else {
      Err(Box::new(Diagnostic::new(
        format!(
          "cannot generate `{name}`: rule mixes labeled and unlabeled alternatives",
        ),
        rule.name.range(),
      )
      .code("export")))
    }
  }

  fn enumeration(
    &self,
    name: &'src str,
    mut variants: Vec<&'src str>,
  ) -> RustDeclaration<'src> {
    variants.sort_unstable();

    RustDeclaration::Enumeration {
      name,
      shorthand: Self::shorthand(name),
      variants: variants
        .into_iter()
        .map(|variant| (variant, self.leaves(variant)))
        .collect(),
    }
  }

  fn generate(
    context: &'a Context<'a, 'src>,
    language: &'a Language,
    source: &'src str,
    messages: Option<&'src str>,
  ) -> Result<String, Vec<Diagnostic>> {
    let grammar = context.grammar();

    let syntax = Self { context, language };

    let mut declarations = vec![
      RustDeclaration::Tokens(
        grammar
          .tokens
          .iter()
          .map(|token| token.name)
          .chain(grammar.layouts.iter().map(|layout| layout.name))
          .map(|name| (name.text, syntax.kind(name.text)))
          .collect(),
      ),
      RustDeclaration::Language {
        grammar: source,
        messages,
      },
    ];

    let mut errors = Vec::new();

    let mut structures = HashSet::new();

    for rule in &grammar.rules {
      match syntax.declaration(rule) {
        Ok(declaration) => declarations.extend(declaration),
        Err(error) => errors.push(*error),
      }

      for label in rule.labels() {
        if structures.insert(label) {
          declarations.push(syntax.structure(label));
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

  fn kinds(&self, child: &RustChild<'src>) -> Vec<SyntaxKind> {
    match child {
      RustChild::Node(node) => self
        .leaves(node)
        .into_iter()
        .map(|leaf| self.kind(leaf))
        .collect(),
      RustChild::Tokens(kinds) => kinds.clone(),
    }
  }

  fn leaves(&self, name: &'src str) -> Vec<&'src str> {
    let Some(rule) = self.context.rule(name) else {
      return vec![name];
    };

    if rule.inline() {
      self
        .variants(rule)
        .unwrap_or_default()
        .into_iter()
        .flat_map(|variant| self.leaves(variant))
        .collect()
    } else if rule.labeled() {
      rule.labels()
    } else {
      vec![name]
    }
  }

  fn method(name: &str, many: bool) -> String {
    let mut method = String::new();

    for (i, character) in name.chars().enumerate() {
      if character.is_uppercase() {
        if i > 0 {
          method.push('_');
        }

        method.extend(character.to_lowercase());
      } else {
        method.push(character);
      }
    }

    if !many {
      method
    } else if let Some(stem) = method.strip_suffix('y')
      && !stem.ends_with(['a', 'e', 'i', 'o', 'u'])
    {
      format!("{stem}ies")
    } else if method.ends_with(['s', 'x'])
      || method.ends_with("ch")
      || method.ends_with("sh")
    {
      format!("{method}es")
    } else {
      format!("{method}s")
    }
  }

  fn named(&self, name: &str) -> bool {
    self
      .context
      .grammar()
      .rules
      .iter()
      .any(|rule| rule.name.text == name || rule.labels().contains(&name))
  }

  fn occurrences(
    &self,
    expression: &Expression<'src>,
    kinds: &[SyntaxKind],
    inlined: &Inlined<'src>,
  ) -> Option<usize> {
    match expression {
      Expression::Annotated { expression, .. }
      | Expression::Field { expression, .. } => {
        self.occurrences(expression, kinds, inlined)
      }
      Expression::Eof(_) => Some(0),
      Expression::Literal(token) | Expression::Name(token) => {
        match self.context.rule(token.text) {
          Some(rule) if rule.inline() => {
            let inlined = inlined.enter(rule)?;

            Self::same(rule.alternatives.iter().map(|alternative| {
              self.occurrences(&alternative.expression, kinds, &inlined)
            }))
          }
          Some(_) => Some(usize::from(
            self
              .leaves(token.text)
              .iter()
              .any(|leaf| kinds.contains(&self.kind(leaf))),
          )),
          None => Some(usize::from(kinds.contains(&self.kind(token.text)))),
        }
      }
      Expression::Choice(expressions) => Self::same(
        expressions
          .iter()
          .map(|expression| self.occurrences(expression, kinds, inlined)),
      ),
      Expression::Repetition { expression, .. } => {
        match self.occurrences(expression, kinds, inlined) {
          Some(0) => Some(0),
          _ => None,
        }
      }
      Expression::Sequence(expressions) => {
        expressions.iter().try_fold(0, |count, expression| {
          Some(count + self.occurrences(expression, kinds, inlined)?)
        })
      }
    }
  }

  fn parameter(
    &self,
    expression: &Expression<'src>,
    many: bool,
  ) -> Option<RustParameter<'src>> {
    let (name, inner) = match Self::unannotated(expression) {
      Expression::Field { expression, name } => {
        (name.text.to_owned(), Self::unannotated(expression))
      }
      inner @ Expression::Name(token) => {
        (Self::method(token.text, many), inner)
      }
      _ => return None,
    };

    let node = match inner {
      Expression::Name(token) => match self.context.rule(token.text) {
        Some(rule) if self.typed(rule) => Some(token.text),
        Some(_) => return None,
        None => None,
      },
      Expression::Literal(_) => None,
      Expression::Choice(choices)
        if choices.iter().all(|choice| self.token(choice)) =>
      {
        None
      }
      _ => return None,
    };

    Some(RustParameter { name, node })
  }

  fn position(
    &self,
    expression: &Expression<'src>,
    target: &Expression<'src>,
    kinds: &[SyntaxKind],
  ) -> RustPosition {
    if ptr::eq(expression, target) {
      return RustPosition::Found {
        index: Some(0),
        many: false,
      };
    }

    let after = || {
      RustPosition::After(self.occurrences(
        expression,
        kinds,
        &Inlined::default(),
      ))
    };

    match expression {
      Expression::Annotated { expression, .. }
      | Expression::Field { expression, .. } => {
        self.position(expression, target, kinds)
      }
      Expression::Eof(_) | Expression::Literal(_) | Expression::Name(_) => {
        after()
      }
      Expression::Choice(expressions) => expressions
        .iter()
        .map(|expression| self.position(expression, target, kinds))
        .find(|position| matches!(position, RustPosition::Found { .. }))
        .unwrap_or_else(after),
      Expression::Repetition {
        expression: inner,
        operator,
      } => match self.position(inner, target, kinds) {
        RustPosition::Found { index, many } => RustPosition::Found {
          index,
          many: many || operator.kind != TokenKind::Question,
        },
        RustPosition::After(_) => after(),
      },
      Expression::Sequence(expressions) => {
        let mut count = Some(0);

        for expression in expressions {
          match self.position(expression, target, kinds) {
            RustPosition::Found { index, many } => {
              return RustPosition::Found {
                index: count.zip(index).map(|(a, b)| a + b),
                many,
              };
            }
            RustPosition::After(n) => count = count.zip(n).map(|(a, b)| a + b),
          }
        }

        RustPosition::After(count)
      }
    }
  }

  fn repetition(
    &self,
    inner: &Expression<'src>,
    operator: TokenKind,
  ) -> Option<Vec<RustPart<'src>>> {
    let elements = Self::unannotated(inner)
      .elements()
      .iter()
      .map(Self::unannotated)
      .collect::<Vec<&Expression>>();

    if operator != TokenKind::Question {
      let [element] = elements.as_slice() else {
        return None;
      };

      return Some(vec![RustPart::Repeated {
        parameter: self.parameter(element, true)?,
        separator: None,
      }]);
    }

    if let [element, next] = elements.as_slice()
      && let Some(separator) = self.separator(element, next)
    {
      return Some(vec![RustPart::Repeated {
        parameter: self.parameter(element, true)?,
        separator: Some(separator),
      }]);
    }

    let mut before = Vec::new();

    let mut after = Vec::new();

    let mut parameter = None;

    for element in elements {
      if let Expression::Literal(token) = element {
        if parameter.is_some() {
          after.push(token.unescape());
        } else {
          before.push(token.unescape());
        }

        continue;
      }

      if parameter.is_some() {
        return None;
      }

      parameter = Some(self.parameter(element, false)?);
    }

    Some(
      parameter
        .map(|parameter| RustPart::Optional {
          after,
          before,
          parameter,
        })
        .into_iter()
        .collect(),
    )
  }

  fn same(mut counts: impl Iterator<Item = Option<usize>>) -> Option<usize> {
    let first = counts.next()??;
    counts.all(|count| count == Some(first)).then_some(first)
  }

  fn separator(
    &self,
    element: &Expression<'src>,
    next: &Expression<'src>,
  ) -> Option<String> {
    let Expression::Repetition {
      expression: inner,
      operator,
    } = Self::unannotated(next)
    else {
      return None;
    };

    if operator.kind != TokenKind::Star {
      return None;
    }

    let [separator, item] = Self::unannotated(inner).elements() else {
      return None;
    };

    let Expression::Literal(separator) = Self::unannotated(separator) else {
      return None;
    };

    let parameter = self.parameter(element, false)?;

    (self.parameter(item, false)? == parameter).then(|| separator.unescape())
  }

  fn shorthand(name: &str) -> Option<String> {
    let shorthand = Self::method(name, false);

    (!RESERVED.contains(&shorthand.as_str())).then_some(shorthand)
  }

  fn structure(&self, name: &'src str) -> RustDeclaration<'src> {
    let accessors = self.accessors(name);

    let constructor = self.constructor(name).filter(|constructor| {
      let (method, _) = constructor.method(name);

      accessors.iter().all(|accessor| accessor.name != method)
        && (constructor.flat() || !self.named(&format!("{name}Builder")))
    });

    RustDeclaration::Structure {
      accessors,
      constructor,
      kind: self.kind(name),
      name,
      shorthand: Self::shorthand(name),
    }
  }

  fn targets<'e>(
    expression: &'e Expression<'src>,
    targets: &mut Vec<(
      Option<&'src str>,
      &'e Expression<'src>,
      &'e Expression<'src>,
    )>,
  ) {
    match expression {
      Expression::Annotated {
        expression: inner, ..
      }
      | Expression::Repetition {
        expression: inner, ..
      } => {
        Self::targets(inner, targets);
      }
      Expression::Eof(_) | Expression::Literal(_) | Expression::Name(_) => {
        targets.push((None, expression, expression));
      }
      Expression::Choice(expressions) | Expression::Sequence(expressions) => {
        for expression in expressions {
          Self::targets(expression, targets);
        }
      }
      Expression::Field {
        expression: inner,
        name,
      } => targets.push((Some(name.text), expression, inner)),
    }
  }

  fn token(&self, expression: &Expression<'src>) -> bool {
    match expression {
      Expression::Literal(_) => true,
      Expression::Name(token) => self.context.rule(token.text).is_none(),
      _ => false,
    }
  }

  fn typed(&self, rule: &Rule<'src>) -> bool {
    !rule.inline()
      || self
        .variants(rule)
        .is_some_and(|variants| !variants.is_empty())
  }

  fn unannotated<'e>(expression: &'e Expression<'src>) -> &'e Expression<'src> {
    match expression {
      Expression::Annotated { expression, .. } => Self::unannotated(expression),
      _ => expression,
    }
  }

  fn variants(&self, rule: &Rule<'src>) -> Option<Vec<&'src str>> {
    let mut variants = Vec::new();

    for alternative in &rule.alternatives {
      let (Expression::Eof(token)
      | Expression::Literal(token)
      | Expression::Name(token)) = &alternative.expression
      else {
        return None;
      };

      if alternative.label.is_some() {
        return None;
      }

      if self.context.rule(token.text).is_some()
        && !variants.contains(&token.text)
      {
        variants.push(token.text);
      }
    }

    Some(variants)
  }
}
