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

  fn bind_before(
    &mut self,
    parent: &SyntaxNode,
    bindings: &mut Peekable<slice::Iter<(usize, Binding)>>,
    end: TextSize,
    labels: &[(&str, &Range<usize>, SyntaxNode)],
  ) {
    while let Some((offset, binding)) = bindings.peek() {
      let Ok(start) = TextSize::try_from(*offset) else {
        return;
      };

      if start >= end {
        return;
      }

      let Some(token) = parent
        .child_or_token_at_range(TextRange::at(start, 1.into()))
        .and_then(NodeOrToken::into_token)
        .filter(|token| token.text_range().start() == start)
      else {
        return;
      };

      self.bind(&token, binding, labels);

      bindings.next();
    }
  }

  pub(crate) fn build(language: &'a Language, parse: &Parse) -> Index {
    let labels = Self::labels(parse);

    let mut indexer = Self::new(language);

    let mut bindings = parse.bindings.iter().peekable();

    let mut stack = Vec::<SyntaxNode>::new();

    for event in parse.syntax().preorder() {
      match event {
        WalkEvent::Enter(node) => {
          if let Some(parent) = stack.last() {
            indexer.bind_before(
              parent,
              &mut bindings,
              node.text_range().start(),
              &labels,
            );
          }

          indexer.enter(&node);

          stack.push(node);
        }
        WalkEvent::Leave(node) => {
          indexer.bind_before(
            &node,
            &mut bindings,
            node.text_range().end(),
            &labels,
          );

          stack.pop();

          indexer.leave(&node);
        }
      }
    }

    indexer.finish(parse, &labels)
  }

  fn child(
    parent: &SyntaxNode,
    index: usize,
    range: &Range<usize>,
  ) -> Option<SyntaxElement> {
    let index_of = |element: &SyntaxElement| match element {
      NodeOrToken::Node(node) => node.index(),
      NodeOrToken::Token(token) => token.index(),
    };

    parent
      .child_or_token_at_range(Self::text_range(range)?)
      .filter(|element| index_of(element) == index)
      .or_else(|| parent.children_with_tokens().nth(index))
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

  fn diverge(
    old: SyntaxNode,
    new: SyntaxNode,
  ) -> Option<(SyntaxNode, SyntaxNode, Range<usize>, Range<usize>)> {
    let (old_green, new_green) = (old.green(), new.green());

    let (old_len, new_len) =
      (old_green.children().len(), new_green.children().len());

    let prefix = old_green
      .children()
      .zip(new_green.children())
      .take_while(|(old, new)| Self::same(*old, *new))
      .count();

    if prefix == old_len && prefix == new_len {
      return None;
    }

    let suffix = old_green
      .children()
      .rev()
      .zip(new_green.children().rev())
      .take(old_len.min(new_len) - prefix)
      .take_while(|(old, new)| Self::same(*old, *new))
      .count();

    let old_children = prefix..old_len - suffix;

    let new_children = prefix..new_len - suffix;

    if old_children.len() == 1 && new_children.len() == 1 {
      let child = |node: &SyntaxNode, green: &GreenNodeData| {
        let offset = green
          .children()
          .take(prefix)
          .map(|child| usize::from(child.text_len()))
          .sum::<usize>();

        let start = usize::from(node.text_range().start()) + offset;

        let len = usize::from(green.children().nth(prefix)?.text_len());

        Self::child(node, prefix, &(start..start + len))?.into_node()
      };

      if let (Some(old_child), Some(new_child)) =
        (child(&old, old_green), child(&new, new_green))
        && old_child.kind() == new_child.kind()
      {
        return Self::diverge(old_child, new_child);
      }
    }

    Some((old, new, old_children, new_children))
  }

  fn elements(
    parent: &SyntaxNode,
    children: &Range<usize>,
  ) -> Option<Vec<SyntaxElement>> {
    if children.is_empty() {
      return Some(Vec::new());
    }

    let span = Self::span(parent, &(children.start..children.start + 1));

    let first = Self::child(parent, children.start, &span)?;

    Some(
      iter::successors(Some(first), SyntaxElement::next_sibling_or_token)
        .take(children.len())
        .collect(),
    )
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

  fn fielded(bindings: &[(usize, Binding)]) -> bool {
    bindings.iter().any(|(_, binding)| match binding {
      Binding::Definition { field, .. } | Binding::Reference { field, .. } => {
        field.is_some()
      }
      Binding::Import => false,
    })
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

  fn finish(
    mut self,
    parse: &Parse,
    labels: &[(&str, &Range<usize>, SyntaxNode)],
  ) -> Index {
    for (definition, _) in mem::take(&mut self.deferred) {
      self.place(definition, self.index.definitions[definition].scope);
    }

    self.anchor_references(labels);

    self.type_definitions(parse);

    let slots = vec![Slot::Pending; self.index.references.len()];

    self.resolve(slots)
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
    let labels = if Self::fielded(&parse.bindings) {
      Self::labels(parse)
    } else {
      Vec::new()
    };

    let mut indexer = Self::new(language);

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

    indexer.finish(parse, &labels)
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

  fn new(language: &'a Language) -> Self {
    Self {
      anchored: Vec::new(),
      deferred: Vec::new(),
      index: Index::default(),
      language,
      owners: FxHashMap::default(),
      stack: Vec::new(),
    }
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

  fn preceding(
    element: &SyntaxElement,
    start: usize,
    scoped: impl Fn(&SyntaxNode) -> bool,
  ) -> usize {
    let starts_at = |element: &SyntaxElement| {
      usize::from(element.text_range().start()) == start
    };

    iter::successors(Some(element.clone()), |element| {
      element.parent().map(NodeOrToken::Node)
    })
    .take_while(starts_at)
    .map(|child| {
      let siblings = iter::successors(
        child.prev_sibling_or_token(),
        SyntaxElement::prev_sibling_or_token,
      )
      .take_while(starts_at)
      .filter_map(NodeOrToken::into_node)
      .map(|sibling| sibling.descendants().filter(&scoped).count())
      .sum::<usize>();

      let parent = child.parent().is_some_and(|parent| {
        usize::from(parent.text_range().start()) == start && scoped(&parent)
      });

      siblings + usize::from(parent)
    })
    .sum()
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
    mut index: Index,
    old: &Parse,
    new: &Parse,
  ) -> Option<Index> {
    let root = new.syntax();

    let Some((old_parent, new_parent, old_children, new_children)) =
      Self::diverge(old.syntax(), root.clone())
    else {
      return (old.bindings == new.bindings).then_some(index);
    };

    let (old_children, new_children) =
      if Self::span(&old_parent, &old_children).is_empty() {
        if old_children.start > 0 {
          (
            old_children.start - 1..old_children.end,
            new_children.start - 1..new_children.end,
          )
        } else {
          (
            old_children.start..old_children.end + 1,
            new_children.start..new_children.end + 1,
          )
        }
      } else {
        (old_children, new_children)
      };

    let span = Self::span(&old_parent, &old_children);

    if span.is_empty() {
      return None;
    }

    let start = span.start;

    let old_end = span.end;

    let end = Self::span(&new_parent, &new_children).end;

    let old_elements = Self::elements(&old_parent, &old_children)?;

    let new_elements = Self::elements(&new_parent, &new_children)?;

    let shift = |offset: usize| {
      if offset >= old_end {
        offset - old_end + end
      } else {
        offset
      }
    };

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

    let scoped = |node: &SyntaxNode| {
      node.kind() == SyntaxKind::ROOT || language.scope(node.kind())
    };

    let region = old_elements
      .iter()
      .filter_map(|element| element.as_node())
      .flat_map(SyntaxNode::descendants)
      .filter(scoped)
      .map(|node| Range::<usize>::from(node.text_range()))
      .collect::<Vec<Range<usize>>>();

    let s0 = index
      .scopes
      .partition_point(|scope| scope.range.start < start)
      + Self::preceding(old_elements.first()?, start, scoped);

    let s1 = s0 + region.len();

    if index
      .scopes
      .get(s0..s1)?
      .iter()
      .map(|scope| &scope.range)
      .ne(&region)
    {
      return None;
    }

    let depth = old_parent.ancestors().filter(scoped).count();

    let chain = Index::ancestors(&index.scopes, s0.checked_sub(1)?)
      .collect::<Vec<usize>>();

    let stack = chain
      .get(chain.len().checked_sub(depth)?..)?
      .iter()
      .rev()
      .copied()
      .collect::<Vec<usize>>();

    if s1 > s0 && index.scopes[s0].parent != stack.last().copied() {
      return None;
    }

    let d0 = index
      .definitions
      .partition_point(|definition| definition.range.start < start);

    let d1 = index
      .definitions
      .partition_point(|definition| definition.range.start < old_end);

    let r0 = index
      .references
      .partition_point(|reference| reference.range.start < start);

    let r1 = index
      .references
      .partition_point(|reference| reference.range.start < old_end);

    let i0 = index
      .imports
      .partition_point(|import| import.range.start < start);

    let i1 = index
      .imports
      .partition_point(|import| import.range.start < old_end);

    if index.definitions[..d0].iter().any(|definition| {
      definition.scoped
        && (definition.scope >= s0
          || index.scopes[definition.scope].range.start
            <= definition.range.start)
    }) {
      return None;
    }

    let suffix_definitions = index.definitions.split_off(d1);

    let removed = index.definitions.split_off(d0);

    let suffix_references = index.references.split_off(r1);

    index.references.truncate(r0);

    let suffix_imports = index.imports.split_off(i1);

    index.imports.truncate(i0);

    let suffix_scopes = index.scopes.split_off(s1);

    index.scopes.truncate(s0);

    let mut maps = stack
      .iter()
      .map(|scope| mem::take(&mut index.scopes[*scope].definitions))
      .collect::<Vec<FxHashMap<String, Vec<usize>>>>();

    for (id, definition) in removed.iter().enumerate() {
      if definition.scope >= s0 {
        continue;
      }

      let map =
        &mut maps[stack.iter().position(|scope| *scope == definition.scope)?];

      let ids = map.get_mut(&definition.name)?;

      ids.retain(|other| *other != d0 + id);

      if ids.is_empty() {
        map.remove(&definition.name);
      }
    }

    let labels = if Self::fielded(&new.bindings) {
      Self::labels(new)
    } else {
      Vec::new()
    };

    let mut indexer = Self {
      anchored: Vec::new(),
      deferred: Vec::new(),
      index,
      language,
      owners: FxHashMap::default(),
      stack: stack.clone(),
    };

    let mut bindings = new.bindings[new_first..new_after].iter().peekable();

    let events = new_elements.into_iter().flat_map(|element| match element {
      NodeOrToken::Node(node) => node.preorder_with_tokens().collect(),
      NodeOrToken::Token(token) => vec![
        WalkEvent::Enter(NodeOrToken::Token(token.clone())),
        WalkEvent::Leave(NodeOrToken::Token(token)),
      ],
    });

    for event in events {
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

    let definitions_after = indexer.index.definitions.len();

    let references_after = indexer.index.references.len();

    let scopes_after = indexer.index.scopes.len();

    let definition_index = |id: usize| {
      if id >= d1 {
        id - d1 + definitions_after
      } else {
        id
      }
    };

    let reference_index = |id: usize| {
      if id >= r1 {
        id - r1 + references_after
      } else {
        id
      }
    };

    let scope_index = |id: usize| {
      if id >= s1 { id - s1 + scopes_after } else { id }
    };

    let renumber = |map: &mut FxHashMap<String, Vec<usize>>| {
      if definitions_after != d1 {
        for id in map.values_mut().flatten() {
          *id = definition_index(*id);
        }
      }
    };

    for (scope, mut map) in stack.iter().zip(maps) {
      renumber(&mut map);

      for (name, ids) in
        mem::take(&mut indexer.index.scopes[*scope].definitions)
      {
        let existing = map.entry(name).or_default();

        let position = existing
          .iter()
          .position(|id| *id >= definitions_after)
          .unwrap_or(existing.len());

        existing.splice(position..position, ids);
      }

      indexer.index.scopes[*scope].definitions = map;
    }

    for scope in &mut indexer.index.scopes[..s0] {
      scope.range.end = shift(scope.range.end);
    }

    for definition in &mut indexer.index.definitions[..d0] {
      definition.node.end = shift(definition.node.end);
    }

    for reference in &mut indexer.index.references[..r0] {
      reference.resolved = reference.resolved.map(definition_index);
    }

    indexer
      .index
      .scopes
      .extend(suffix_scopes.into_iter().map(|mut scope| {
        renumber(&mut scope.definitions);

        Scope {
          parent: scope.parent.map(scope_index),
          range: shift(scope.range.start)..shift(scope.range.end),
          ..scope
        }
      }));

    indexer
      .index
      .definitions
      .extend(suffix_definitions.into_iter().map(|definition| {
        DefinitionData {
          members: definition.members.map(scope_index),
          node: shift(definition.node.start)..shift(definition.node.end),
          range: shift(definition.range.start)..shift(definition.range.end),
          scope: scope_index(definition.scope),
          typed: definition.typed.map(reference_index),
          ..definition
        }
      }));

    indexer
      .index
      .references
      .extend(suffix_references.into_iter().map(|reference| Reference {
        lookup: match reference.lookup {
          Lookup::Member { qualifier } if (r0..r1).contains(&qualifier) => {
            Lookup::Opaque
          }
          Lookup::Member { qualifier } => Lookup::Member {
            qualifier: reference_index(qualifier),
          },
          lookup => lookup,
        },
        range: shift(reference.range.start)..shift(reference.range.end),
        resolved: reference.resolved.map(definition_index),
        scope: scope_index(reference.scope),
        ..reference
      }));

    indexer
      .index
      .imports
      .extend(suffix_imports.into_iter().map(|import| Import {
        range: shift(import.range.start)..shift(import.range.end),
        ..import
      }));

    let requalified = (0..r0)
      .chain(references_after..indexer.index.references.len())
      .filter(|reference| {
        let reference = &indexer.index.references[*reference];

        let Some(Binding::Reference { field, member, .. }) =
          new.binding(reference.range.start)
        else {
          return false;
        };

        field.is_some()
          || *member
            && reference.range.start >= end
            && reference.lookup == Lookup::Opaque
      })
      .collect::<Vec<usize>>();

    for reference in &requalified {
      indexer.requalify(new, &root, *reference)?;
    }

    indexer.anchor_references(&labels);

    if !old.types.is_empty() || !new.types.is_empty() {
      for definition in &mut indexer.index.definitions {
        definition.typed = None;
      }

      indexer.owners.clear();

      for (index, definition) in indexer.index.definitions.iter().enumerate() {
        let owner = root
          .covering_element(Self::text_range(&definition.range)?)
          .into_token()?
          .parent()?;

        indexer.owners.entry(owner).or_default().push(index);
      }

      indexer.type_definitions(new);

      let slots = vec![Slot::Pending; indexer.index.references.len()];

      return Some(indexer.resolve(slots));
    }

    let names = removed
      .iter()
      .chain(&indexer.index.definitions[d0..definitions_after])
      .map(|definition| definition.name.as_str())
      .collect::<FxHashSet<&str>>();

    let mut dirty = indexer
      .index
      .references
      .iter()
      .enumerate()
      .map(|(id, reference)| {
        (r0..references_after).contains(&id)
          || !names.is_empty() && names.contains(reference.name.as_str())
      })
      .collect::<Vec<bool>>();

    for reference in requalified {
      dirty[reference] = true;
    }

    loop {
      let spread = indexer
        .index
        .references
        .iter()
        .enumerate()
        .filter(|(id, reference)| {
          !dirty[*id]
            && matches!(
              reference.lookup,
              Lookup::Member { qualifier } if dirty[qualifier],
            )
        })
        .map(|(id, _)| id)
        .collect::<Vec<usize>>();

      if spread.is_empty() {
        break;
      }

      for id in spread {
        dirty[id] = true;
      }
    }

    let slots = indexer
      .index
      .references
      .iter()
      .zip(dirty)
      .map(|(reference, dirty)| {
        if dirty {
          Slot::Pending
        } else {
          Slot::Resolved(reference.resolved)
        }
      })
      .collect::<Vec<Slot>>();

    Some(indexer.resolve(slots))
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

  fn resolve(mut self, mut slots: Vec<Slot>) -> Index {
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

  fn same(
    old: NodeOrToken<&GreenNodeData, &GreenTokenData>,
    new: NodeOrToken<&GreenNodeData, &GreenTokenData>,
  ) -> bool {
    match (old, new) {
      (NodeOrToken::Node(old), NodeOrToken::Node(new)) => {
        ptr::eq(old, new)
          || old.kind() == new.kind()
            && old.text_len() == new.text_len()
            && old.children().len() == new.children().len()
            && old
              .children()
              .zip(new.children())
              .all(|(old, new)| Self::same(old, new))
      }
      (NodeOrToken::Token(old), NodeOrToken::Token(new)) => {
        ptr::eq(old, new) || old == new
      }
      _ => false,
    }
  }

  fn scope(&self, node: &SyntaxNode) -> bool {
    node.kind() == SyntaxKind::ROOT || self.language.scope(node.kind())
  }

  fn span(parent: &SyntaxNode, children: &Range<usize>) -> Range<usize> {
    let green = parent.green();

    let start = usize::from(parent.text_range().start())
      + green
        .children()
        .take(children.start)
        .map(|child| usize::from(child.text_len()))
        .sum::<usize>();

    let len = green
      .children()
      .skip(children.start)
      .take(children.len())
      .map(|child| usize::from(child.text_len()))
      .sum::<usize>();

    start..start + len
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
