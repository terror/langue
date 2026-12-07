use super::*;

#[derive(Debug)]
pub(crate) struct Document {
  index: Index,
  parse: Parse,
  text: Text,
}

impl Document {
  pub(crate) fn definition(
    &self,
    position: lsp_types::Position,
  ) -> Option<lsp_types::Range> {
    let definition = self.index.definition_at(self.text.offset(position))?;

    Some(
      self
        .text
        .range(self.index.definitions[definition].range.clone()),
    )
  }

  pub(crate) fn diagnostics(
    &self,
    language: &Language,
  ) -> Vec<lsp_types::Diagnostic> {
    self
      .parse
      .errors
      .iter()
      .cloned()
      .chain(self.index.diagnostics(language))
      .map(|diagnostic| lsp_types::Diagnostic {
        message: diagnostic.message,
        range: self.text.range(diagnostic.range),
        severity: Some(lsp_types::DiagnosticSeverity::ERROR),
        source: Some(env!("CARGO_PKG_NAME").into()),
        ..lsp_types::Diagnostic::default()
      })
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
      .map(|node| self.text.range(node.text_range().into()))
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

  pub(crate) fn highlights(
    &self,
    position: lsp_types::Position,
  ) -> Vec<lsp_types::DocumentHighlight> {
    self
      .occurrences(position, true)
      .into_iter()
      .enumerate()
      .map(|(i, range)| lsp_types::DocumentHighlight {
        kind: Some(if i == 0 {
          lsp_types::DocumentHighlightKind::WRITE
        } else {
          lsp_types::DocumentHighlightKind::READ
        }),
        range,
      })
      .collect()
  }

  pub(crate) fn hover(
    &self,
    language: &Language,
    position: lsp_types::Position,
  ) -> Option<lsp_types::Hover> {
    let (range, definition) =
      self.index.occurrence_at(self.text.offset(position))?;

    let definition = &self.index.definitions[definition];

    Some(lsp_types::Hover {
      contents: lsp_types::HoverContents::Markup(lsp_types::MarkupContent {
        kind: lsp_types::MarkupKind::PlainText,
        value: format!(
          "{} {}",
          language.kinds[definition.kind].name, definition.name
        ),
      }),
      range: Some(self.text.range(range)),
    })
  }

  pub(crate) fn new(language: &Language, text: String) -> Self {
    let parse = language.parse(&text);

    Self {
      index: Index::new(language, &parse),
      parse,
      text: Text::new(text),
    }
  }

  pub(crate) fn occurrences(
    &self,
    position: lsp_types::Position,
    include_definition: bool,
  ) -> Vec<lsp_types::Range> {
    let Some(definition) = self.index.definition_at(self.text.offset(position))
    else {
      return Vec::new();
    };

    include_definition
      .then(|| &self.index.definitions[definition].range)
      .into_iter()
      .chain(
        self
          .index
          .references_to(definition)
          .map(|reference| &reference.range),
      )
      .map(|range| self.text.range(range.clone()))
      .collect()
  }

  pub(crate) fn prepare_rename(
    &self,
    position: lsp_types::Position,
  ) -> Option<lsp_types::Range> {
    let (range, _) = self.index.occurrence_at(self.text.offset(position))?;
    Some(self.text.range(range))
  }

  pub(crate) fn rename(
    &self,
    language: &Language,
    position: lsp_types::Position,
    name: &str,
  ) -> jsonrpc::Result<Option<Vec<lsp_types::TextEdit>>> {
    let Some(definition) = self.index.definition_at(self.text.offset(position))
    else {
      return Ok(None);
    };

    let token = self.index.definitions[definition].token;

    if !language.lexes_as(name, token) {
      return Err(jsonrpc::Error::invalid_params(format!(
        "`{name}` is not a valid `{}`",
        language.name(token),
      )));
    }

    Ok(Some(
      self
        .occurrences(position, true)
        .into_iter()
        .map(|range| lsp_types::TextEdit::new(range, name.into()))
        .collect(),
    ))
  }

  pub(crate) fn selection_range(
    &self,
    position: lsp_types::Position,
  ) -> Option<lsp_types::SelectionRange> {
    let offset = TextSize::try_from(self.text.offset(position)).ok()?;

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
        range: self.text.range(range.into()),
      })
    })
  }

  pub(crate) fn semantic_tokens(
    &self,
    language: &Language,
  ) -> Vec<lsp_types::SemanticToken> {
    let mut tokens = Vec::new();

    let mut previous = lsp_types::Position::new(0, 0);

    for token in self
      .parse
      .syntax()
      .descendants_with_tokens()
      .filter_map(NodeOrToken::into_token)
    {
      let Some(highlight) = language.highlights.get(token.kind()) else {
        continue;
      };

      let mut start = usize::from(token.text_range().start());

      for line in token.text().split_inclusive('\n') {
        let text = line.trim_end_matches('\n');

        let position = self.text.position(start);

        start += line.len();

        if text.is_empty() {
          continue;
        }

        tokens.push(lsp_types::SemanticToken {
          delta_line: position.line - previous.line,
          delta_start: if position.line == previous.line {
            position.character - previous.character
          } else {
            position.character
          },
          length: u32::try_from(text.encode_utf16().count())
            .unwrap_or(u32::MAX),
          token_modifiers_bitset: 0,
          token_type: highlight,
        });

        previous = position;
      }
    }

    tokens
  }
}
