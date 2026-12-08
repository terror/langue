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

          if !token.text().is_empty()
            && let Some((_, binding)) =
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

  pub(crate) fn reindex(
    language: &'a Language,
    index: &Index,
    old: &Parse,
    new: &Parse,
    edit: &Edit,
  ) -> Option<Index> {
    let covering = match old
      .syntax()
      .covering_element(Self::text_range(&edit.range)?)
    {
      NodeOrToken::Node(node) => node,
      NodeOrToken::Token(token) => token.parent()?,
    };

    let before = covering
      .ancestors()
      .find(|node| language.scope(node.kind()))?;

    let start = usize::from(before.text_range().start());

    let old_end = usize::from(before.text_range().end());

    let end = old_end - edit.range.len() + edit.text.len();

    let shift = |offset: usize| {
      if offset >= old_end {
        offset - old_end + end
      } else {
        offset
      }
    };

    let root = new.syntax();

    let after = root
      .covering_element(Self::text_range(&(start..end))?)
      .ancestors()
      .find(|node| {
        node.kind() == before.kind()
          && Range::<usize>::from(node.text_range()) == (start..end)
      })?;

    if !Self::siblings_shared(&before, &after) {
      return None;
    }

    let bindings = |parse: &Parse, start: usize, end: usize| {
      (
        parse
          .bindings
          .partition_point(|(offset, _)| *offset < start),
        parse.bindings.partition_point(|(offset, _)| *offset < end),
      )
    };

    let (old_first, old_after) = bindings(old, start, old_end);

    let (new_first, new_after) = bindings(new, start, end);

    if old.bindings[..old_first] != new.bindings[..new_first]
      || old.bindings.len() - old_after != new.bindings.len() - new_after
      || !old.bindings[old_after..]
        .iter()
        .zip(&new.bindings[new_after..])
        .all(|((old, binding), (new, other))| {
          shift(*old) == *new && binding == other
        })
    {
      return None;
    }

    let scopes = index
      .scopes
      .iter()
      .enumerate()
      .filter(|(_, scope)| scope.range == (start..old_end))
      .map(|(index, _)| index)
      .collect::<Vec<usize>>();

    let [scope] = scopes.as_slice() else {
      return None;
    };

    let scope = *scope;

    let scope_end = scope
      + 1
      + index.scopes[scope + 1..]
        .iter()
        .take_while(|other| other.parent.is_some_and(|parent| parent >= scope))
        .count();

    let split = |starts: &mut dyn Iterator<Item = usize>| {
      let starts = starts.collect::<Vec<usize>>();
      (
        starts.partition_point(|offset| *offset < start),
        starts.partition_point(|offset| *offset < old_end),
      )
    };

    let (definition, definition_end) = split(
      &mut index
        .definitions
        .iter()
        .map(|definition| definition.range.start),
    );

    let (reference, reference_end) = split(
      &mut index
        .references
        .iter()
        .map(|reference| reference.range.start),
    );

    let (import, import_end) =
      split(&mut index.imports.iter().map(|import| import.range.start));

    if index.definitions[..definition].iter().any(|definition| {
      scope < definition.scope && definition.scope < scope_end
    }) {
      return None;
    }

    let labels = Self::labels(new);

    let mut indexer = Self {
      anchored: Vec::new(),
      deferred: Vec::new(),
      index: Index {
        definitions: index.definitions[..definition].to_vec(),
        imports: index.imports[..import].to_vec(),
        references: index.references[..reference].to_vec(),
        scopes: index.scopes[..scope].to_vec(),
      },
      language,
      owners: FxHashMap::default(),
      stack: index.scopes[scope].parent.map_or_else(Vec::new, |parent| {
        let mut stack =
          Index::ancestors(&index.scopes, parent).collect::<Vec<usize>>();
        stack.reverse();
        stack
      }),
    };

    for scope in &mut indexer.index.scopes {
      scope.range.end = shift(scope.range.end);
    }

    for definition in &mut indexer.index.definitions {
      definition.node.end = shift(definition.node.end);
    }

    let mut bindings = new.bindings[new_first..new_after].iter().peekable();

    for event in after.preorder_with_tokens() {
      match event {
        WalkEvent::Enter(NodeOrToken::Node(node)) => indexer.enter(&node),
        WalkEvent::Enter(NodeOrToken::Token(token)) => {
          let offset = usize::from(token.text_range().start());

          if !token.text().is_empty()
            && let Some((_, binding)) =
              bindings.next_if(|(other, _)| *other == offset)
          {
            indexer.bind(&token, binding, &labels);
          }
        }
        WalkEvent::Leave(NodeOrToken::Node(node)) => indexer.leave(&node),
        WalkEvent::Leave(NodeOrToken::Token(_)) => {}
      }
    }

    if !indexer.deferred.is_empty() {
      return None;
    }

    let new_scope_end = indexer.index.scopes.len();

    let new_reference_end = indexer.index.references.len();

    let scope_index = |index: usize| {
      if index >= scope_end {
        index - scope_end + new_scope_end
      } else {
        index
      }
    };

    indexer
      .index
      .scopes
      .extend(index.scopes[scope_end..].iter().map(|scope| Scope {
        definitions: FxHashMap::default(),
        parent: scope.parent.map(scope_index),
        range: shift(scope.range.start)..shift(scope.range.end),
      }));

    indexer.index.definitions.extend(
      index.definitions[definition_end..]
        .iter()
        .map(|definition| DefinitionData {
          members: definition.members.map(scope_index),
          node: shift(definition.node.start)..shift(definition.node.end),
          range: shift(definition.range.start)..shift(definition.range.end),
          scope: scope_index(definition.scope),
          ..definition.clone()
        }),
    );

    indexer.index.references.extend(
      index.references[reference_end..]
        .iter()
        .map(|reference| Reference {
          range: shift(reference.range.start)..shift(reference.range.end),
          scope: scope_index(reference.scope),
          ..reference.clone()
        }),
    );

    indexer
      .index
      .imports
      .extend(index.imports[import_end..].iter().map(|import| Import {
        path: import.path.clone(),
        range: shift(import.range.start)..shift(import.range.end),
      }));

    for reference in
      (0..reference).chain(new_reference_end..indexer.index.references.len())
    {
      indexer.requalify(new, &root, reference)?;
    }

    indexer.anchor_references(&labels);

    for scope in &mut indexer.index.scopes {
      scope.definitions.clear();
    }

    for (index, definition) in indexer.index.definitions.iter().enumerate() {
      indexer.index.scopes[definition.scope]
        .definitions
        .entry(definition.name.clone())
        .or_default()
        .push(index);
    }

    for definition in &mut indexer.index.definitions {
      definition.typed = None;
    }

    if !new.types.is_empty() {
      indexer.owners.clear();

      for (index, definition) in indexer.index.definitions.iter().enumerate() {
        let owner = root
          .covering_element(Self::text_range(&definition.range)?)
          .into_token()?
          .parent()?;

        indexer.owners.entry(owner).or_default().push(index);
      }

      indexer.type_definitions(new);
    }

    Some(indexer.resolve())
  }

  fn requalify(
    &mut self,
    parse: &Parse,
    root: &SyntaxNode,
    reference: usize,
  ) -> Option<()> {
    let range = self.index.references[reference].range.clone();

    let Some(Binding::Reference { field, member, .. }) =
      parse.binding(range.start)
    else {
      return Some(());
    };

    if field.is_none() && !member {
      return Some(());
    }

    let token = root
      .covering_element(Self::text_range(&range)?)
      .into_token()?;

    let lookup = match field {
      Some(field) => {
        self.anchored.push((reference, token, field.clone()));
        Lookup::Opaque
      }
      None => self.qualify(&token),
    };

    self.index.references[reference].lookup = lookup;

    Some(())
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

  fn siblings_shared(before: &SyntaxNode, after: &SyntaxNode) -> bool {
    let (Some(old), Some(new)) = (before.parent(), after.parent()) else {
      return before.parent().is_none() && after.parent().is_none();
    };

    let skip = before.index();

    old.kind() == new.kind()
      && after.index() == skip
      && old.green().children().len() == new.green().children().len()
      && old
        .green()
        .children()
        .zip(new.green().children())
        .enumerate()
        .all(|(index, pair)| {
          index == skip
            || match pair {
              (NodeOrToken::Node(old), NodeOrToken::Node(new)) => {
                std::ptr::eq(old, new)
              }
              (NodeOrToken::Token(old), NodeOrToken::Token(new)) => {
                std::ptr::eq(old, new)
              }
              _ => false,
            }
        })
      && Self::siblings_shared(&old, &new)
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
