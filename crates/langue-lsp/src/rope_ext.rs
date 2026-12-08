use super::*;

pub(crate) trait RopeExt {
  fn apply(&mut self, edit: &Edit);

  fn byte_to_lsp_position(&self, byte: usize) -> lsp_types::Position;

  fn edit(&self, change: lsp_types::TextDocumentContentChangeEvent) -> Edit;

  fn lsp_position_to_byte(&self, position: lsp_types::Position) -> usize;

  fn lsp_range(&self, range: Range<usize>) -> lsp_types::Range;
}

impl RopeExt for Rope {
  fn apply(&mut self, edit: &Edit) {
    let start = self.byte_to_char(edit.range.start);

    self.remove(start..self.byte_to_char(edit.range.end));

    self.insert(start, &edit.text);
  }

  fn byte_to_lsp_position(&self, byte: usize) -> lsp_types::Position {
    let line = self.byte_to_line(byte);

    let character = self.char_to_utf16_cu(self.byte_to_char(byte))
      - self.char_to_utf16_cu(self.line_to_char(line));

    lsp_types::Position::new(
      u32::try_from(line).unwrap_or(u32::MAX),
      u32::try_from(character).unwrap_or(u32::MAX),
    )
  }

  fn edit(&self, change: lsp_types::TextDocumentContentChangeEvent) -> Edit {
    Edit {
      range: change.range.map_or(0..self.len_bytes(), |range| {
        let start = self.lsp_position_to_byte(range.start);
        let end = self.lsp_position_to_byte(range.end);
        start.min(end)..start.max(end)
      }),
      text: change.text,
    }
  }

  fn lsp_position_to_byte(&self, position: lsp_types::Position) -> usize {
    let Some(row) = usize::try_from(position.line)
      .ok()
      .filter(|&row| row < self.len_lines())
    else {
      return self.len_bytes();
    };

    let line = self.line(row);

    let breaks = line
      .chars_at(line.len_chars())
      .reversed()
      .take_while(|character| matches!(character, '\r' | '\n'))
      .count();

    let units = usize::try_from(position.character)
      .unwrap_or(usize::MAX)
      .min(line.len_utf16_cu() - breaks);

    self.char_to_byte(self.line_to_char(row) + line.utf16_cu_to_char(units))
  }

  fn lsp_range(&self, range: Range<usize>) -> lsp_types::Range {
    lsp_types::Range::new(
      self.byte_to_lsp_position(range.start),
      self.byte_to_lsp_position(range.end),
    )
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn edit() {
    #[track_caller]
    fn case(
      range: Option<lsp_types::Range>,
      expected: Range<usize>,
      text: &str,
    ) {
      let mut rope = Rope::from_str("a😀b");

      let edit = rope.edit(lsp_types::TextDocumentContentChangeEvent {
        range,
        range_length: None,
        text: "c".into(),
      });

      assert_eq!(
        edit,
        Edit {
          range: expected,
          text: "c".into(),
        },
      );

      rope.apply(&edit);

      assert_eq!(rope.to_string(), text);
    }

    case(None, 0..6, "c");
    case(
      Some(lsp_types::Range::new(
        lsp_types::Position::new(0, 1),
        lsp_types::Position::new(0, 3),
      )),
      1..5,
      "acb",
    );
    case(
      Some(lsp_types::Range::new(
        lsp_types::Position::new(0, 3),
        lsp_types::Position::new(0, 1),
      )),
      1..5,
      "acb",
    );
  }

  #[test]
  fn lsp_position_to_byte() {
    #[track_caller]
    fn case(text: &str, line: u32, character: u32, expected: usize) {
      assert_eq!(
        Rope::from_str(text)
          .lsp_position_to_byte(lsp_types::Position::new(line, character)),
        expected,
      );
    }

    case("foo\n😀bar", 1, 2, 8);
    case("foo\r\nbar", 0, 10, 3);
    case("foo\rbar", 1, 1, 5);
    case("foo", 1, 0, 3);
  }

  #[test]
  fn lsp_range() {
    assert_eq!(
      Rope::from_str("a\r😀b c").lsp_range(2..7),
      lsp_types::Range::new(
        lsp_types::Position::new(1, 0),
        lsp_types::Position::new(1, 3),
      ),
    );
  }
}
