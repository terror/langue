use super::*;

pub(crate) struct Indexer<'a> {
  index: Index,
  language: &'a Language,
  stack: Vec<usize>,
}

impl<'a> Indexer<'a> {
  fn bind(&mut self, token: &SyntaxToken, binding: &Binding) {
    match binding {
      Binding::Definition { kind, outer } => self.define(token, *kind, *outer),
      Binding::Import => self.import(token),
      Binding::Reference { kinds } => self.refer(token, kinds),
    }
  }

  fn define(&mut self, token: &SyntaxToken, kind: usize, outer: bool) {
    let range = Range::<usize>::from(token.text_range());

    let name = token.text().to_owned();

    let scope = self
      .stack
      .iter()
      .rev()
      .nth(usize::from(outer))
      .or(self.stack.first())
      .copied()
      .unwrap_or_default();

    self.index.scopes[scope]
      .definitions
      .entry(name.clone())
      .or_default()
      .push(self.index.definitions.len());

    self.index.definitions.push(Definition {
      kind,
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
        definitions: HashMap::new(),
        parent: self.stack.iter().rev().nth(1).copied(),
        range: node.text_range().into(),
      });
    }
  }

  fn import(&mut self, token: &SyntaxToken) {
    self.index.imports.push(Self::unquote(token.text()).into());
  }

  pub(crate) fn index(language: &'a Language, parse: &Parse) -> Index {
    let mut indexer = Self {
      index: Index::default(),
      language,
      stack: Vec::new(),
    };

    for event in parse.syntax().preorder_with_tokens() {
      match event {
        WalkEvent::Enter(NodeOrToken::Node(node)) => indexer.enter(&node),
        WalkEvent::Enter(NodeOrToken::Token(token)) => {
          if let Some(binding) =
            parse.bindings.get(&usize::from(token.text_range().start()))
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

  fn refer(&mut self, token: &SyntaxToken, kinds: &[usize]) {
    let name = token.text().to_owned();

    self.index.references.push(Reference {
      builtin: kinds
        .iter()
        .copied()
        .find(|kind| self.language.kinds[*kind].builtins.contains(&name)),
      kinds: kinds.to_vec(),
      name,
      range: token.text_range().into(),
      resolved: None,
      scope: self.stack.last().copied().unwrap_or_default(),
    });
  }

  fn resolve(mut self) -> Index {
    let index = &mut self.index;

    for reference in &mut index.references {
      reference.resolved = Index::ancestors(&index.scopes, reference.scope)
        .find_map(|scope| {
          index.scopes[scope]
            .definitions
            .get(&reference.name)?
            .iter()
            .copied()
            .find(|definition| {
              let definition = &index.definitions[*definition];
              reference.kinds.contains(&definition.kind)
                && definition.visible(self.language, reference.range.start)
            })
        });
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
