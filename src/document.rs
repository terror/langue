use super::*;

#[derive(Debug)]
pub(crate) struct Document {
  lines: Vec<usize>,
  parse: Parse,
  text: String,
}

impl Document {
  pub(crate) fn diagnostics(&self) -> Vec<lsp_types::Diagnostic> {
    self
      .parse
      .errors
      .iter()
      .map(|error| lsp_types::Diagnostic {
        message: error.message.clone(),
        range: self.range(error.range.clone()),
        severity: Some(lsp_types::DiagnosticSeverity::ERROR),
        source: Some(env!("CARGO_PKG_NAME").into()),
        ..lsp_types::Diagnostic::default()
      })
      .collect()
  }

  pub(crate) fn new(language: &Language, text: String) -> Self {
    Self {
      lines: iter::once(0)
        .chain(text.match_indices('\n').map(|(offset, _)| offset + 1))
        .collect(),
      parse: language.parse(&text),
      text,
    }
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
