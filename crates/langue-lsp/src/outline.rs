use super::*;

pub(crate) struct Outline<'a> {
  children: Vec<Vec<usize>>,
  definitions: Vec<Vec<&'a DefinitionData>>,
  document: &'a Document,
  language: &'a Language,
}

impl<'a> Outline<'a> {
  fn children(&self, scope: usize) -> &[usize] {
    self.children.get(scope).map_or(&[], Vec::as_slice)
  }

  fn definitions(&self, scope: usize) -> &[&'a DefinitionData] {
    self.definitions.get(scope).map_or(&[], Vec::as_slice)
  }

  pub(crate) fn new(language: &'a Language, document: &'a Document) -> Self {
    let index = document.index();

    let mut children = vec![Vec::new(); index.scopes.len()];

    for (scope, child) in index.scopes.iter().enumerate() {
      if let Some(parent) = child.parent {
        children[parent].push(scope);
      }
    }

    let mut definitions = vec![Vec::new(); index.scopes.len()];

    for definition in &index.definitions {
      definitions[definition.scope].push(definition);
    }

    Self {
      children,
      definitions,
      document,
      language,
    }
  }

  fn owners(
    &self,
    definitions: &[&DefinitionData],
    children: &[usize],
  ) -> Vec<Option<usize>> {
    let scopes = &self.document.index().scopes;

    let mut owners = vec![None; children.len()];

    for (owner, definition) in definitions.iter().enumerate() {
      let first = children.partition_point(|&child| {
        scopes[child].range.start < definition.node.start
      });

      let contained = children[first..]
        .iter()
        .take_while(|&&child| scopes[child].range.end <= definition.node.end)
        .count();

      for slot in &mut owners[first..first + contained] {
        slot.get_or_insert(owner);
      }
    }

    owners
  }

  pub(crate) fn symbols(&self, scope: usize) -> Vec<lsp_types::DocumentSymbol> {
    let definitions = self.definitions(scope);

    let mut nested = vec![Vec::new(); definitions.len()];

    let mut symbols = Vec::new();

    let children = self.children(scope);

    let owners = self.owners(definitions, children);

    for (&child, owner) in children.iter().zip(owners) {
      match owner {
        Some(owner) => nested[owner].push(child),
        None => symbols.extend(self.symbols(child)),
      }
    }

    for (definition, children) in definitions.iter().zip(nested) {
      #[expect(deprecated)]
      symbols.push(lsp_types::DocumentSymbol {
        children: Some(
          children
            .into_iter()
            .flat_map(|child| self.symbols(child))
            .collect(),
        ),
        deprecated: None,
        detail: None,
        kind: symbol_kind(definition.kind(self.language)),
        name: definition.name.clone(),
        range: self.document.lsp_range(definition.node.clone()),
        selection_range: self.document.lsp_range(definition.range.clone()),
        tags: None,
      });
    }

    symbols.sort_by_key(|symbol| symbol.range.start);

    symbols
  }
}

pub(crate) fn symbol_kind(kind: &Kind) -> lsp_types::SymbolKind {
  match kind.name.as_str() {
    "class" => lsp_types::SymbolKind::CLASS,
    "constant" => lsp_types::SymbolKind::CONSTANT,
    "enum" => lsp_types::SymbolKind::ENUM,
    "field" => lsp_types::SymbolKind::FIELD,
    "function" => lsp_types::SymbolKind::FUNCTION,
    "interface" => lsp_types::SymbolKind::INTERFACE,
    "method" => lsp_types::SymbolKind::METHOD,
    "module" => lsp_types::SymbolKind::MODULE,
    "struct" | "type" => lsp_types::SymbolKind::STRUCT,
    _ => lsp_types::SymbolKind::VARIABLE,
  }
}
