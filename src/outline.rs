use super::*;

pub(crate) struct Outline<'a> {
  children: Vec<Vec<usize>>,
  definitions: Vec<Vec<&'a Definition>>,
  document: &'a Document,
  language: &'a Language,
}

impl<'a> Outline<'a> {
  fn children(&self, scope: usize) -> &[usize] {
    self.children.get(scope).map_or(&[], Vec::as_slice)
  }

  fn definitions(&self, scope: usize) -> &[&'a Definition] {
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

  pub(crate) fn symbols(&self, scope: usize) -> Vec<lsp_types::DocumentSymbol> {
    let definitions = self.definitions(scope);

    let mut nested = vec![Vec::new(); definitions.len()];

    let mut symbols = Vec::new();

    for &child in self.children(scope) {
      let range = &self.document.index().scopes[child].range;

      let owner = definitions.iter().position(|definition| {
        definition.node.start <= range.start && range.end <= definition.node.end
      });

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
        kind: definition.kind(self.language).symbol_kind(),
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
