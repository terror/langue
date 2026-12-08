use super::*;

#[derive(Default)]
pub(crate) struct Cursor {
  character: usize,
  line: usize,
  previous: Option<char>,
}

impl Cursor {
  fn breaks_before(&self, character: char) -> bool {
    match self.previous {
      Some('\n') => true,
      Some('\r') => character != '\n',
      _ => false,
    }
  }

  pub(crate) fn lines<'a>(
    &mut self,
    text: &'a str,
  ) -> Vec<(lsp_types::Position, &'a str)> {
    let mut lines = Vec::new();

    let mut position = self.position();

    let mut start = 0;

    for (index, character) in text.char_indices() {
      if self.breaks_before(character) {
        if start < index {
          lines.push((position, &text[start..index]));
        }

        self.line += 1;
        self.character = 0;

        position = self.position();
        start = index;
      }

      self.character += character.len_utf16();
      self.previous = Some(character);
    }

    if start < text.len() {
      lines.push((position, &text[start..]));
    }

    lines
  }

  fn position(&self) -> lsp_types::Position {
    lsp_types::Position::new(
      u32::try_from(self.line).unwrap_or(u32::MAX),
      u32::try_from(self.character).unwrap_or(u32::MAX),
    )
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn lines() {
    #[track_caller]
    fn case(texts: &[&str], expected: &[(u32, u32, &str)]) {
      let mut cursor = Cursor::default();

      assert_eq!(
        texts
          .iter()
          .flat_map(|text| cursor.lines(text))
          .map(|(position, text)| (position.line, position.character, text))
          .collect::<Vec<(u32, u32, &str)>>(),
        expected,
      );
    }

    case(&["foo\nbar"], &[(0, 0, "foo\n"), (1, 0, "bar")]);
    case(&["😀", "", "foo"], &[(0, 0, "😀"), (0, 2, "foo")]);
    case(&["foo\r", "bar"], &[(0, 0, "foo\r"), (1, 0, "bar")]);
    case(
      &["foo\r", "\nbar"],
      &[(0, 0, "foo\r"), (0, 4, "\n"), (1, 0, "bar")],
    );
  }
}
