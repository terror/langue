use super::*;

#[derive(Debug)]
pub(crate) struct Document {
  index: Index,
  lines: Vec<usize>,
  parse: Parse,
  text: String,
}

impl Document {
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
      .map(|error| lsp_types::Diagnostic {
        message: error.message.clone(),
        range: self.range(error.range.clone()),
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
      .map(|node| self.range(node.text_range().into()))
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

  pub(crate) fn new(language: &Language, text: String) -> Self {
    let parse = language.parse(&text);

    Self {
      index: Index::new(language, &parse),
      lines: iter::once(0)
        .chain(text.match_indices('\n').map(|(offset, _)| offset + 1))
        .collect(),
      parse,
      text,
    }
  }

  fn offset(&self, position: lsp_types::Position) -> usize {
    let Some(&start) = usize::try_from(position.line)
      .ok()
      .and_then(|line| self.lines.get(line))
    else {
      return self.text.len();
    };

    let mut units = 0;

    for (offset, character) in self.text[start..].char_indices() {
      if character == '\n' || units >= position.character {
        return start + offset;
      }

      units += u32::try_from(character.len_utf16()).unwrap_or(u32::MAX);
    }

    self.text.len()
  }

  fn position(&self, offset: usize) -> lsp_types::Position {
    let line = self.lines.partition_point(|&start| start <= offset) - 1;

    let character = self.text[self.lines[line]..offset].encode_utf16().count();

    lsp_types::Position::new(
      u32::try_from(line).unwrap_or(u32::MAX),
      u32::try_from(character).unwrap_or(u32::MAX),
    )
  }

  pub(crate) fn range(&self, range: Range<usize>) -> lsp_types::Range {
    lsp_types::Range::new(self.position(range.start), self.position(range.end))
  }

  pub(crate) fn selection_range(
    &self,
    position: lsp_types::Position,
  ) -> Option<lsp_types::SelectionRange> {
    let offset = TextSize::try_from(self.offset(position)).ok()?;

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
        range: self.range(range.into()),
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
      let Some(highlight) = language.highlight(token.kind()) else {
        continue;
      };

      let mut start = usize::from(token.text_range().start());

      for line in token.text().split_inclusive('\n') {
        let text = line.trim_end_matches('\n');

        let position = self.position(start);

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

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn range() {
    let language = "grammar foo; token bar = /[^ ]+/; Baz = bar*;"
      .parse::<Language>()
      .unwrap();

    let document = Document::new(&language, "a\n😀b c".into());

    assert_eq!(
      document.range(2..7),
      lsp_types::Range::new(
        lsp_types::Position::new(1, 0),
        lsp_types::Position::new(1, 3),
      ),
    );
  }
}
