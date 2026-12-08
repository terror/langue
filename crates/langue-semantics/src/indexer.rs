use super::*;

pub struct Indexer<'a> {
  index: Index,
  language: &'a Language,
  stack: Vec<usize>,
}

impl<'a> Indexer<'a> {
  fn bind(&mut self, token: &SyntaxToken, binding: &Binding) {
    match binding {
      Binding::Definition { kind, placement } => {
        self.define(token, *kind, *placement);
      }
      Binding::Import => self.import(token),
      Binding::Reference { kinds, member } => {
        self.refer(token, kinds, *member);
      }
    }
  }

  fn define(
    &mut self,
    token: &SyntaxToken,
    kind: usize,
    placement: Option<Placement>,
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
      None => (inner, None),
      Some(Placement::Members) => (outer, Some(inner)),
      Some(Placement::Outer) => (outer, None),
    };

    self.index.scopes[scope]
      .definitions
      .entry(name.clone())
      .or_default()
      .push(self.index.definitions.len());

    self.index.definitions.push(DefinitionData {
      kind,
      members,
      name,
      node: token
        .parent()
        .map_or(range.clone(), |node| node.text_range().into()),
      range,
      scope,
      token: token.kind(),
    });
  }

  fn enter(&mut self, node: &SyntaxNode) {
    if self.scope(node) {
      self.stack.push(self.index.scopes.len());

      self.index.scopes.push(Scope {
        definitions: FxHashMap::default(),
        parent: self.stack.iter().rev().nth(1).copied(),
        range: node.text_range().into(),
      });
    }
  }

  fn import(&mut self, token: &SyntaxToken) {
    self.index.imports.push(Self::unquote(token.text()).into());
  }

  pub(crate) fn index(
    language: &'a Language,
    parse: &Parse,
    mut visit: impl FnMut(&SyntaxToken),
  ) -> Index {
    let mut indexer = Self {
      index: Index::default(),
      language,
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
            indexer.bind(&token, binding);
          }
        }
        WalkEvent::Leave(NodeOrToken::Node(node)) => indexer.leave(&node),
        WalkEvent::Leave(NodeOrToken::Token(_)) => {}
      }
    }

    indexer.resolve()
  }

  fn leave(&mut self, node: &SyntaxNode) {
    if self.scope(node) {
      self.stack.pop();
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

  fn refer(&mut self, token: &SyntaxToken, kinds: &[usize], member: bool) {
    let name = token.text().to_owned();

    let lookup = if member {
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
    for reference in 0..self.index.references.len() {
      let resolved = self
        .index
        .resolve(self.language, &self.index.references[reference]);

      self.index.references[reference].resolved = resolved;
    }

    self.index
  }

  fn scope(&self, node: &SyntaxNode) -> bool {
    node.kind() == SyntaxKind::ROOT || self.language.scope(node.kind())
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
