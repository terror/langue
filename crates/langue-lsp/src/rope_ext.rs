use super::*;

pub(crate) trait RopeExt {
  fn apply(&mut self, edit: &Edit);

  fn byte_to_lsp_position(&self, byte: usize) -> lsp_types::Position;

  fn edit(&self, change: lsp_types::TextDocumentContentChangeEvent) -> Edit;

  fn line_width(&self, row: usize) -> usize;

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

    let first = self.line_to_char(line);

    let last = self.byte_to_char(byte);

    let carriage = last > first && self.char(last - 1) == '\r';

    let character = self.char_to_utf16_cu(last)
      - self.char_to_utf16_cu(first)
      - usize::from(carriage);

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

  fn line_width(&self, row: usize) -> usize {
    let line = self.line(row);

    let breaks = line
      .chars_at(line.len_chars())
      .reversed()
      .take_while(|character| matches!(character, '\r' | '\n'))
      .count();

    line.len_utf16_cu() - breaks
  }

  fn lsp_position_to_byte(&self, position: lsp_types::Position) -> usize {
    let Some(row) = usize::try_from(position.line)
      .ok()
      .filter(|&row| row < self.len_lines())
    else {
      return self.len_bytes();
    };

    let units = usize::try_from(position.character)
      .unwrap_or(usize::MAX)
      .min(self.line_width(row));

    self.char_to_byte(
      self.line_to_char(row) + self.line(row).utf16_cu_to_char(units),
    )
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
    #[track_caller]
    fn case(
      text: &str,
      range: Range<usize>,
      start: (u32, u32),
      end: (u32, u32),
    ) {
      assert_eq!(
        Rope::from_str(text).lsp_range(range),
        lsp_types::Range::new(
          lsp_types::Position::new(start.0, start.1),
          lsp_types::Position::new(end.0, end.1),
        ),
      );
    }

    case("a\r😀b c", 2..7, (1, 0), (1, 3));
    case("a\r\nb", 0..2, (0, 0), (0, 1));
  }
}
