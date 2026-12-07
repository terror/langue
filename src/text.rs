use super::*;

#[derive(Debug)]
pub(crate) struct Text {
  lines: Vec<usize>,
  text: String,
}

impl Text {
  pub(crate) fn as_str(&self) -> &str {
    &self.text
  }

  pub(crate) fn new(text: String) -> Self {
    Self {
      lines: iter::once(0)
        .chain(text.match_indices('\n').map(|(offset, _)| offset + 1))
        .collect(),
      text,
    }
  }

  pub(crate) fn offset(&self, position: lsp_types::Position) -> usize {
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

  pub(crate) fn position(&self, offset: usize) -> lsp_types::Position {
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
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn range() {
    assert_eq!(
      Text::new("a\n😀b c".into()).range(2..7),
      lsp_types::Range::new(
        lsp_types::Position::new(1, 0),
        lsp_types::Position::new(1, 3),
      ),
    );
  }
}
