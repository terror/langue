use super::*;

pub struct Indexer<'a> {
  anchored: Vec<(usize, SyntaxToken, String)>,
  deferred: Vec<(usize, Range<usize>)>,
  index: Index,
  language: &'a Language,
  owners: FxHashMap<SyntaxNode, Vec<usize>>,
  stack: Vec<usize>,
}

impl<'a> Indexer<'a> {
  #[must_use]
  pub fn anchor(
    parse: &Parse,
    token: &SyntaxToken,
    field: &str,
  ) -> Option<Range<usize>> {
    Self::find_anchor(&Self::labels(parse), token, field).cloned()
  }

  fn anchor_references(
    &mut self,
    labels: &[(&str, &Range<usize>, SyntaxNode)],
  ) {
    for (reference, token, field) in mem::take(&mut self.anchored) {
      let Some(range) = Self::find_anchor(labels, &token, &field) else {
        continue;
      };

      let Some(qualifier) = self.index.first_reference(range) else {
        continue;
      };

      self.index.references[reference].lookup = Lookup::Member { qualifier };
    }
  }

  fn bind(
    &mut self,
    token: &SyntaxToken,
    binding: &Binding,
    labels: &[(&str, &Range<usize>, SyntaxNode)],
  ) {
    match binding {
      Binding::Definition {
        field,
        kind,
        placement,
      } => {
        let target = field
          .as_deref()
          .and_then(|field| Self::find_anchor(labels, token, field));

        self.define(token, *kind, *placement, target);
      }
      Binding::Import => self.import(token),
      Binding::Reference {
        field,
        kinds,
        member,
      } => {
        self.refer(token, kinds, *member, field.as_deref());
      }
    }
  }

  fn define(
    &mut self,
    token: &SyntaxToken,
    kind: usize,
    placement: Option<Placement>,
    target: Option<&Range<usize>>,
  ) {
    let range = Range::<usize>::from(token.text_range());

    let name = token.text().to_owned();

    let inner = self.stack.last().copied().unwrap_or_default();

    let outer = self
      .stack
      .iter()
      .rev()
      .nth(1)
      .or(self.stack.first())
      .copied()
      .unwrap_or_default();

    let (scope, members) = match placement {
      Some(Placement::Members) => (outer, Some(inner)),
      Some(Placement::Outer) => (outer, None),
      None | Some(Placement::Rebind) => (inner, None),
    };

    let definition = self.index.definitions.len();

    if let Some(parent) = token.parent() {
      self.owners.entry(parent).or_default().push(definition);
    }

    self.index.definitions.push(DefinitionData {
      kind,
      members,
      name,
      node: token
        .parent()
        .map_or(range.clone(), |node| node.text_range().into()),
      range,
      rebind: placement == Some(Placement::Rebind),
      scope,
      scoped: target.is_some(),
      token: token.kind(),
      typed: None,
    });

    match target {
      Some(target) => self.deferred.push((definition, target.clone())),
      None => self.place(definition, scope),
    }
  }

  fn enter(&mut self, node: &SyntaxNode) {
    if self.scope(node) {
      self.stack.push(self.index.scopes.len());

      self.index.scopes.push(Scope {
        definitions: FxHashMap::default(),
        parent: self.stack.iter().rev().nth(1).copied(),
        range: node.text_range().into(),
      });

      self.place_deferred(node);
    }
  }

  fn find_anchor<'p>(
    labels: &[(&str, &'p Range<usize>, SyntaxNode)],
    token: &SyntaxToken,
    field: &str,
  ) -> Option<&'p Range<usize>> {
    iter::successors(token.parent(), SyntaxNode::parent).find_map(|ancestor| {
      labels
        .iter()
        .find(|(name, _, owner)| *name == field && *owner == ancestor)
        .map(|(_, range, _)| *range)
    })
  }

  fn import(&mut self, token: &SyntaxToken) {
    self.index.imports.push(Import {
      path: Self::unquote(token.text()).into(),
      range: token.text_range().into(),
    });
  }

  pub(crate) fn index(
    language: &'a Language,
    parse: &Parse,
    mut visit: impl FnMut(&SyntaxToken),
  ) -> Index {
    let labels = Self::labels(parse);

    let mut indexer = Self {
      anchored: Vec::new(),
      deferred: Vec::new(),
      index: Index::default(),
      language,
      owners: FxHashMap::default(),
      stack: Vec::new(),
    };

    let mut bindings = parse.bindings.iter().peekable();

    for event in parse.syntax().preorder_with_tokens() {
      match event {
        WalkEvent::Enter(NodeOrToken::Node(node)) => indexer.enter(&node),
        WalkEvent::Enter(NodeOrToken::Token(token)) => {
          visit(&token);

          let start = usize::from(token.text_range().start());

          if let Some((_, binding)) =
            bindings.next_if(|(offset, _)| *offset == start)
          {
            indexer.bind(&token, binding, &labels);
          }
        }
        WalkEvent::Leave(NodeOrToken::Node(node)) => indexer.leave(&node),
        WalkEvent::Leave(NodeOrToken::Token(_)) => {}
      }
    }

    for (definition, _) in mem::take(&mut indexer.deferred) {
      indexer.place(definition, indexer.index.definitions[definition].scope);
    }

    indexer.anchor_references(&labels);

    indexer.type_definitions(parse);

    indexer.resolve()
  }

  fn labels(parse: &Parse) -> Vec<(&str, &Range<usize>, SyntaxNode)> {
    let root = parse.syntax();

    parse
      .labels
      .iter()
      .filter_map(|(name, range)| {
        Some((name.as_str(), range, Self::owner(&root, range)?))
      })
      .collect()
  }

  fn leave(&mut self, node: &SyntaxNode) {
    if self.scope(node) {
      self.stack.pop();
    }
  }

  fn members(&self, slots: &mut [Slot], reference: usize) -> Option<usize> {
    let definition = self.resolve_reference(slots, reference)?;

    iter::successors(Some(definition), |definition| {
      let typed = self.index.definitions[*definition].typed?;
      self.resolve_reference(slots, typed)
    })
    .take(self.index.definitions.len())
    .find_map(|definition| self.index.definitions[definition].members)
  }

  fn owner(root: &SyntaxNode, range: &Range<usize>) -> Option<SyntaxNode> {
    let range = Self::text_range(range)?;

    iter::successors(Some(root.covering_element(range)), |element| {
      element.parent().map(NodeOrToken::Node)
    })
    .take_while(|element| element.text_range() == range)
    .last()?
    .parent()
  }

  fn place(&mut self, definition: usize, scope: usize) {
    self.index.definitions[definition].scope = scope;

    self.index.scopes[scope]
      .definitions
      .entry(self.index.definitions[definition].name.clone())
      .or_default()
      .push(definition);
  }

  fn place_deferred(&mut self, node: &SyntaxNode) {
    let range = Range::<usize>::from(node.text_range());

    let scope = self.index.scopes.len() - 1;

    let (ready, deferred) = mem::take(&mut self.deferred)
      .into_iter()
      .partition::<Vec<(usize, Range<usize>)>, _>(|(_, target)| {
        target.start <= range.start && range.end <= target.end
      });

    self.deferred = deferred;

    for (definition, _) in ready {
      self.place(definition, scope);
    }
  }

  pub fn qualifier(
    language: &Language,
    element: Option<SyntaxElement>,
  ) -> Option<SyntaxToken> {
    let element =
      iter::successors(element, SyntaxElement::prev_sibling_or_token).find(
        |element| match element {
          NodeOrToken::Node(_) => true,
          NodeOrToken::Token(token) => {
            !language.trivia(token.kind()) && !language.literal(token.kind())
          }
        },
      )?;

    let node = match element {
      NodeOrToken::Node(node) => node,
      NodeOrToken::Token(token) => return Some(token),
    };

    let start = node.text_range().start();

    iter::successors(node.last_token(), SyntaxToken::prev_token)
      .take_while(|token| token.text_range().start() >= start)
      .find(|token| !language.trivia(token.kind()))
  }

  fn qualify(&self, token: &SyntaxToken) -> Lookup {
    let Some(qualifier) =
      Self::qualifier(self.language, token.prev_sibling_or_token())
    else {
      return Lookup::Opaque;
    };

    match self
      .index
      .reference_starting_at(qualifier.text_range().start().into())
    {
      Some(qualifier) => Lookup::Member { qualifier },
      None => Lookup::Opaque,
    }
  }

  fn refer(
    &mut self,
    token: &SyntaxToken,
    kinds: &[usize],
    member: bool,
    field: Option<&str>,
  ) {
    let name = token.text().to_owned();

    if let Some(field) = field {
      self.anchored.push((
        self.index.references.len(),
        token.clone(),
        field.into(),
      ));
    }

    let lookup = if field.is_some() {
      Lookup::Opaque
    } else if member {
      self.qualify(token)
    } else {
      Lookup::Lexical
    };

    let builtin = match lookup {
      Lookup::Lexical => kinds
        .iter()
        .copied()
        .find(|kind| self.language.kinds[*kind].builtins.contains(&name)),
      Lookup::Member { .. } | Lookup::Opaque => None,
    };

    self.index.references.push(Reference {
      builtin,
      kinds: kinds.to_vec(),
      lookup,
      name,
      range: token.text_range().into(),
      resolved: None,
      scope: self.stack.last().copied().unwrap_or_default(),
    });
  }

  fn resolve(mut self) -> Index {
    let mut slots = vec![Slot::Pending; self.index.references.len()];

    for reference in 0..slots.len() {
      self.resolve_reference(&mut slots, reference);
    }

    for (reference, slot) in self.index.references.iter_mut().zip(slots) {
      reference.resolved = match slot {
        Slot::Resolved(definition) => definition,
        Slot::Pending | Slot::Resolving => None,
      };
    }

    self.index
  }

  fn resolve_reference(
    &self,
    slots: &mut [Slot],
    reference: usize,
  ) -> Option<usize> {
    match slots[reference] {
      Slot::Pending => {}
      Slot::Resolved(definition) => return definition,
      Slot::Resolving => return None,
    }

    slots[reference] = Slot::Resolving;

    let data = &self.index.references[reference];

    let definition = match data.lookup {
      Lookup::Lexical => Index::ancestors(&self.index.scopes, data.scope)
        .find_map(|scope| self.index.find(self.language, scope, data)),
      Lookup::Member { qualifier } => self
        .members(slots, qualifier)
        .and_then(|scope| self.index.find(self.language, scope, data)),
      Lookup::Opaque => None,
    };

    slots[reference] = Slot::Resolved(definition);

    definition
  }

  fn scope(&self, node: &SyntaxNode) -> bool {
    node.kind() == SyntaxKind::ROOT || self.language.scope(node.kind())
  }

  pub(crate) fn text_range(range: &Range<usize>) -> Option<TextRange> {
    Some(TextRange::new(
      TextSize::try_from(range.start).ok()?,
      TextSize::try_from(range.end).ok()?,
    ))
  }

  fn type_definitions(&mut self, parse: &Parse) {
    let root = parse.syntax();

    for range in &parse.types {
      let Some(typed) = self.typed(&root, range) else {
        continue;
      };

      let Some(reference) = self.index.first_reference(range) else {
        continue;
      };

      for definition in &self.owners[&typed] {
        self.index.definitions[*definition].typed = Some(reference);
      }
    }
  }

  fn typed(
    &self,
    root: &SyntaxNode,
    range: &Range<usize>,
  ) -> Option<SyntaxNode> {
    let node = match root.covering_element(Self::text_range(range)?) {
      NodeOrToken::Node(node) => node,
      NodeOrToken::Token(token) => token.parent()?,
    };

    node.ancestors().find(|node| self.owners.contains_key(node))
  }

  fn unquote(text: &str) -> &str {
    for quote in ['"', '\''] {
      if let Some(inner) = text
        .strip_prefix(quote)
        .and_then(|rest| rest.strip_suffix(quote))
      {
        return inner;
      }
    }

    text
  }
}
