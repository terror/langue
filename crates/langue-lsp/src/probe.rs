use super::*;

pub struct Probe {
  rope: Rope,
  uri: lsp_types::Url,
  workspace: Workspace,
}

impl Probe {
  #[must_use]
  pub fn completion(&self, language: &Language, offset: usize) -> Vec<String> {
    self
      .document()
      .completions(language, self.position(offset))
      .into_iter()
      .map(|item| item.label)
      .collect()
  }

  #[must_use]
  pub fn definition(&self, offset: usize) -> Option<Range<usize>> {
    let symbol = self.document().symbol(
      self.position(offset),
      &self.uri,
      self.workspace.exports(),
    )?;

    let range = symbol.location.range;

    Some(
      self.rope.lsp_position_to_byte(range.start)
        ..self.rope.lsp_position_to_byte(range.end),
    )
  }

  fn document(&self) -> &Document {
    &self.workspace.entry(&self.uri).unwrap().document
  }

  #[must_use]
  pub fn highlight(
    &self,
    language: &Language,
    offset: usize,
  ) -> Option<String> {
    let position = self.position(offset);

    let tokens = self.document().semantic_tokens(
      language,
      &self.uri,
      self.workspace.exports(),
      None,
    );

    let mut line = 0;

    let mut start = 0;

    for token in tokens {
      start = if token.delta_line == 0 {
        start + token.delta_start
      } else {
        token.delta_start
      };

      line += token.delta_line;

      if line == position.line
        && (start..start + token.length).contains(&position.character)
      {
        let legend = language.highlights.legend();

        return legend.get(usize::try_from(token.token_type).ok()?).cloned();
      }
    }

    None
  }

  #[must_use]
  pub fn hover(&self, language: &Language, offset: usize) -> Option<String> {
    let hover = self.document().hover(
      language,
      &(),
      self.position(offset),
      &self.uri,
      self.workspace.exports(),
    )?;

    let lsp_types::HoverContents::Markup(content) = hover.contents else {
      return None;
    };

    Some(content.value)
  }

  #[must_use]
  pub fn new(language: &Language, text: &str) -> Self {
    let uri = Self::uri();

    let mut workspace = Workspace::new(language);

    workspace.open(language, &(), &uri, text, 0);

    Self {
      rope: Rope::from_str(text),
      uri,
      workspace,
    }
  }

  fn position(&self, offset: usize) -> lsp_types::Position {
    self.rope.byte_to_lsp_position(offset)
  }

  fn uri() -> lsp_types::Url {
    "file:///probe".parse().unwrap()
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn probe() {
    let language = r"
      grammar foo;
      kind bar: hoisted;
      token name = /[a-z]+/;
      trivia space = /\s+/;
      Items = Item*;
      Item @inline = Baz | Qux;
      Baz = 'baz' name @def(bar) ';';
      Qux = 'qux' name @ref(bar) ';';
    "
    .parse::<Language>()
    .unwrap();

    let probe = Probe::new(&language, "baz a; qux a;");

    assert_eq!(probe.completion(&language, 11), ["a"]);
    assert_eq!(probe.definition(11), Some(4..5));
    assert_eq!(probe.definition(0), None);
    assert_eq!(probe.highlight(&language, 0), Some("keyword".into()));
    assert_eq!(probe.highlight(&language, 3), None);
    assert_eq!(probe.hover(&language, 11), Some("bar a".into()));
    assert_eq!(probe.hover(&language, 0), None);
  }
}
