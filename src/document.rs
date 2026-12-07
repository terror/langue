use super::*;

#[derive(Debug)]
pub(crate) struct Document {
  index: Index,
  parse: Parse,
  rope: Rope,
}

impl Document {
  pub(crate) fn change(
    &mut self,
    language: &Language,
    changes: Vec<lsp_types::TextDocumentContentChangeEvent>,
  ) {
    for change in changes {
      let edit = self.rope.edit(change);

      self.rope.apply(&edit);

      self.parse = language.reparse(&self.parse, &edit, &self.rope.to_string());
    }

    self.index = Index::new(language, &self.parse);
  }

  pub(crate) fn completions(
    &self,
    language: &Language,
    position: lsp_types::Position,
  ) -> Vec<lsp_types::CompletionItem> {
    let offset = self.rope.lsp_position_to_byte(position);

    let prefix = self.rope.byte_slice(..offset).to_string();

    let prefix =
      prefix.trim_end_matches(|c: char| c.is_alphanumeric() || c == '_');

    let names =
      self
        .index
        .visible(language, offset)
        .into_iter()
        .map(|definition| lsp_types::CompletionItem {
          detail: Some(definition.kind(language).name.clone()),
          label: definition.name.clone(),
          ..lsp_types::CompletionItem::default()
        });

    let keywords = language
      .parse(prefix)
      .expected
      .into_iter()
      .filter_map(|kind| language.keyword(kind))
      .map(|keyword| lsp_types::CompletionItem {
        kind: Some(lsp_types::CompletionItemKind::KEYWORD),
        label: keyword.into(),
        ..lsp_types::CompletionItem::default()
      });

    names.chain(keywords).collect()
  }

  pub(crate) fn diagnostics(
    &self,
    language: &Language,
    hooks: &dyn Hooks,
    uri: &lsp_types::Url,
    exports: &Exports,
  ) -> Vec<lsp_types::Diagnostic> {
    let mut diagnostics = self
      .parse
      .errors
      .iter()
      .cloned()
      .chain(self.index.diagnostics(language, |reference| {
        exports.resolve(uri, reference).is_some()
      }))
      .collect::<Vec<Diagnostic>>();

    hooks.validate(&self.parse.syntax(), &mut diagnostics);

    diagnostics
      .into_iter()
      .map(|diagnostic| diagnostic.lsp(&self.rope, uri))
      .collect()
  }

  pub(crate) fn exports(
    &self,
    language: &Language,
  ) -> BTreeSet<(String, usize)> {
    self
      .index
      .exports(language)
      .map(|definition| (definition.name.clone(), definition.kind))
      .collect()
  }

  pub(crate) fn folding_ranges(
    &self,
    language: &Language,
  ) -> Vec<lsp_types::FoldingRange> {
    self
      .parse
      .syntax()
      .descendants()
      .filter(|node| {
        language.scope(node.kind())
          || node
            .first_child_or_token()
            .and_then(NodeOrToken::into_token)
            .is_some_and(|token| matches!(token.text(), "(" | "[" | "{"))
      })
      .map(|node| self.rope.lsp_range(node.text_range().into()))
      .filter(|range| range.start.line < range.end.line)
      .map(|range| (range.start.line, range.end.line))
      .collect::<BTreeSet<(u32, u32)>>()
      .into_iter()
      .map(|(start_line, end_line)| lsp_types::FoldingRange {
        end_line,
        start_line,
        ..lsp_types::FoldingRange::default()
      })
      .collect()
  }

  pub(crate) fn formatting(
    &self,
    language: &Language,
  ) -> Option<Vec<lsp_types::TextEdit>> {
    let text = self.rope.to_string();

    let formatted = language.format(&text).ok()?;

    Some(if formatted == text {
      Vec::new()
    } else {
      vec![lsp_types::TextEdit {
        new_text: formatted,
        range: self.rope.lsp_range(0..text.len()),
      }]
    })
  }

  pub(crate) fn hover(
    &self,
    language: &Language,
    hooks: &dyn Hooks,
    position: lsp_types::Position,
    uri: &lsp_types::Url,
    exports: &Exports,
  ) -> Option<lsp_types::Hover> {
    let offset = self.rope.lsp_position_to_byte(position);

    let external = self.index.reference_at(offset).and_then(|reference| {
      Some((reference, exports.resolve(uri, reference)?))
    });

    let (range, value) =
      if let Some((range, definition)) = self.index.occurrence_at(offset) {
        let definition = &self.index.definitions[definition];

        (
          range,
          format!("{} {}", definition.kind(language).name, definition.name),
        )
      } else if let Some((reference, export)) = external {
        (
          reference.range.clone(),
          format!("{} {}", language.kinds[export.kind].name, reference.name),
        )
      } else {
        let token = self
          .parse
          .syntax()
          .token_at_offset(TextSize::try_from(offset).ok()?)
          .right_biased()?;

        let range = token.text_range();

        (
          usize::from(range.start())..usize::from(range.end()),
          hooks.hover(&token)?,
        )
      };

    Some(lsp_types::Hover {
      contents: lsp_types::HoverContents::Markup(lsp_types::MarkupContent {
        kind: lsp_types::MarkupKind::PlainText,
        value,
      }),
      range: Some(self.rope.lsp_range(range)),
    })
  }

  pub(crate) fn imports(
    &self,
    uri: &lsp_types::Url,
  ) -> HashSet<lsp_types::Url> {
    self
      .index
      .imports
      .iter()
      .filter_map(|import| uri.join(import).ok())
      .collect()
  }

  pub(crate) fn index(&self) -> &Index {
    &self.index
  }

  pub(crate) fn lsp_range(&self, range: Range<usize>) -> lsp_types::Range {
    self.rope.lsp_range(range)
  }

  pub(crate) fn new(language: &Language, text: &str) -> Self {
    let parse = language.parse(text);

    Self {
      index: Index::new(language, &parse),
      parse,
      rope: Rope::from_str(text),
    }
  }

  pub(crate) fn prepare_rename(
    &self,
    position: lsp_types::Position,
    uri: &lsp_types::Url,
    exports: &Exports,
  ) -> Option<lsp_types::Range> {
    let offset = self.rope.lsp_position_to_byte(position);

    if let Some((range, _)) = self.index.occurrence_at(offset) {
      return Some(self.rope.lsp_range(range));
    }

    let reference = self.index.reference_at(offset)?;

    exports.resolve(uri, reference)?;

    Some(self.rope.lsp_range(reference.range.clone()))
  }

  fn reference_kind(
    &self,
    reference: &Reference,
    uri: &lsp_types::Url,
    exports: &Exports,
  ) -> Option<usize> {
    if let Some(definition) = reference.resolved {
      return Some(self.index.definitions[definition].kind);
    }

    if let Some(builtin) = reference.builtin {
      return Some(builtin);
    }

    exports.resolve(uri, reference).map(|symbol| symbol.kind)
  }

  pub(crate) fn references(
    &self,
    target: &lsp_types::Location,
    uri: &lsp_types::Url,
    exports: &Exports,
  ) -> Vec<lsp_types::Location> {
    self
      .index
      .references
      .iter()
      .filter(|reference| {
        self
          .resolve(reference, uri, exports)
          .is_some_and(|symbol| symbol.location == *target)
      })
      .map(|reference| {
        lsp_types::Location::new(
          uri.clone(),
          self.lsp_range(reference.range.clone()),
        )
      })
      .collect()
  }

  fn resolve(
    &self,
    reference: &Reference,
    uri: &lsp_types::Url,
    exports: &Exports,
  ) -> Option<Symbol> {
    match reference.resolved {
      Some(definition) => {
        Some(self.symbol_of(&self.index.definitions[definition], uri))
      }
      None => exports.resolve(uri, reference).cloned(),
    }
  }

  fn scope_symbols(
    &self,
    language: &Language,
    scope: usize,
  ) -> Vec<lsp_types::DocumentSymbol> {
    let definitions = self
      .index
      .definitions
      .iter()
      .filter(|definition| definition.scope == scope)
      .collect::<Vec<&Definition>>();

    let children = self
      .index
      .scopes
      .iter()
      .enumerate()
      .filter(|(_, child)| child.parent == Some(scope))
      .collect::<Vec<(usize, &Scope)>>();

    let owner = |child: &Scope| {
      definitions.iter().position(|definition| {
        definition.node.start <= child.range.start
          && child.range.end <= definition.node.end
      })
    };

    let mut symbols = children
      .iter()
      .filter(|(_, child)| owner(child).is_none())
      .flat_map(|(child, _)| self.scope_symbols(language, *child))
      .collect::<Vec<lsp_types::DocumentSymbol>>();

    for (i, definition) in definitions.iter().enumerate() {
      #[expect(deprecated)]
      symbols.push(lsp_types::DocumentSymbol {
        children: Some(
          children
            .iter()
            .filter(|(_, child)| owner(child) == Some(i))
            .flat_map(|(child, _)| self.scope_symbols(language, *child))
            .collect(),
        ),
        deprecated: None,
        detail: None,
        kind: definition.kind(language).symbol_kind(),
        name: definition.name.clone(),
        range: self.rope.lsp_range(definition.node.clone()),
        selection_range: self.rope.lsp_range(definition.range.clone()),
        tags: None,
      });
    }

    symbols.sort_by_key(|symbol| symbol.range.start);

    symbols
  }

  pub(crate) fn selection_range(
    &self,
    position: lsp_types::Position,
  ) -> Option<lsp_types::SelectionRange> {
    let offset =
      TextSize::try_from(self.rope.lsp_position_to_byte(position)).ok()?;

    let token = self.parse.syntax().token_at_offset(offset).right_biased()?;

    let mut ranges = vec![token.text_range()];

    for node in token.parent_ancestors() {
      if ranges.last() != Some(&node.text_range()) {
        ranges.push(node.text_range());
      }
    }

    ranges.into_iter().rev().fold(None, |parent, range| {
      Some(lsp_types::SelectionRange {
        parent: parent.map(Box::new),
        range: self.rope.lsp_range(range.into()),
      })
    })
  }

  pub(crate) fn semantic_tokens(
    &self,
    language: &Language,
    uri: &lsp_types::Url,
    exports: &Exports,
  ) -> Vec<lsp_types::SemanticToken> {
    let names = self
      .index
      .definitions
      .iter()
      .map(|definition| (definition.range.start, (definition.kind, true)))
      .chain(self.index.references.iter().filter_map(|reference| {
        let kind = self.reference_kind(reference, uri, exports)?;
        Some((reference.range.start, (kind, false)))
      }))
      .collect::<HashMap<usize, (usize, bool)>>();

    let mut tokens = Vec::new();

    let mut previous = lsp_types::Position::new(0, 0);

    for token in self
      .parse
      .syntax()
      .descendants_with_tokens()
      .filter_map(NodeOrToken::into_token)
    {
      let start = usize::from(token.text_range().start());

      let end = usize::from(token.text_range().end());

      let (highlight, modifiers) = match names.get(&start) {
        Some((kind, declaration)) => (
          language.highlights.index(&language.kinds[*kind].name),
          u32::from(*declaration),
        ),
        None => (language.highlights.get(token.kind()), 0),
      };

      let Some(highlight) = highlight else {
        continue;
      };

      for line in self.rope.byte_to_line(start)..=self.rope.byte_to_line(end) {
        let segment = start.max(self.rope.line_to_byte(line))
          ..end.min(self.rope.line_to_byte(line + 1));

        let text = token.text()[segment.start - start..segment.end - start]
          .trim_end_matches(['\r', '\n']);

        if text.is_empty() {
          continue;
        }

        let position = self.rope.byte_to_lsp_position(segment.start);

        tokens.push(lsp_types::SemanticToken {
          delta_line: position.line - previous.line,
          delta_start: if position.line == previous.line {
            position.character - previous.character
          } else {
            position.character
          },
          length: u32::try_from(text.encode_utf16().count())
            .unwrap_or(u32::MAX),
          token_modifiers_bitset: modifiers,
          token_type: highlight,
        });

        previous = position;
      }
    }

    tokens
  }

  pub(crate) fn symbol(
    &self,
    position: lsp_types::Position,
    uri: &lsp_types::Url,
    exports: &Exports,
  ) -> Option<Symbol> {
    let offset = self.rope.lsp_position_to_byte(position);

    if let Some(definition) = self.index.definition_at(offset) {
      return Some(self.symbol_of(&self.index.definitions[definition], uri));
    }

    self.resolve(self.index.reference_at(offset)?, uri, exports)
  }

  pub(crate) fn symbol_of(
    &self,
    definition: &Definition,
    uri: &lsp_types::Url,
  ) -> Symbol {
    Symbol {
      kind: definition.kind,
      location: lsp_types::Location::new(
        uri.clone(),
        self.lsp_range(definition.range.clone()),
      ),
      token: definition.token,
    }
  }

  pub(crate) fn symbols(
    &self,
    language: &Language,
  ) -> Vec<lsp_types::DocumentSymbol> {
    self.scope_symbols(language, 0)
  }
}
