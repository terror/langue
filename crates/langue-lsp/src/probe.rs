use super::*;

pub struct Probe {
  files: Vec<(lsp_types::Url, Rope)>,
  workspace: Workspace,
}

impl Probe {
  #[must_use]
  pub fn completion(
    &self,
    language: &Language,
    file: usize,
    offset: usize,
  ) -> Vec<String> {
    let Some(document) = self.document(file) else {
      return Vec::new();
    };

    document
      .completions(
        language,
        self.position(file, offset),
        &self.files[file].0,
        self.workspace.exports(),
      )
      .into_iter()
      .map(|item| item.label)
      .collect()
  }

  #[must_use]
  pub fn definition(
    &self,
    file: usize,
    offset: usize,
  ) -> Option<(usize, Range<usize>)> {
    let symbol = self.document(file)?.symbol(
      self.position(file, offset),
      &self.files[file].0,
      self.workspace.exports(),
    )?;

    let target = self
      .files
      .iter()
      .position(|(uri, _)| *uri == symbol.location.uri)?;

    let rope = &self.files[target].1;

    let range = symbol.location.range;

    Some((
      target,
      rope.lsp_position_to_byte(range.start)
        ..rope.lsp_position_to_byte(range.end),
    ))
  }

  fn document(&self, file: usize) -> Option<&Document> {
    Some(self.workspace.entry(&self.files[file].0)?.document)
  }

  #[must_use]
  pub fn highlight(
    &self,
    language: &Language,
    file: usize,
    offset: usize,
  ) -> Option<String> {
    let position = self.position(file, offset);

    let tokens = self.document(file)?.semantic_tokens(
      language,
      &self.files[file].0,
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
        let legend = language.legend();

        return legend
          .get(usize::try_from(token.token_type).ok()?)
          .map(|name| (*name).to_owned());
      }
    }

    None
  }

  #[must_use]
  pub fn hover(
    &self,
    language: &Language,
    file: usize,
    offset: usize,
  ) -> Option<String> {
    let hover = self.document(file)?.hover(
      language,
      &(),
      self.position(file, offset),
      &self.files[file].0,
      self.workspace.exports(),
    )?;

    let lsp_types::HoverContents::Markup(content) = hover.contents else {
      return None;
    };

    Some(content.value)
  }

  pub fn new(
    language: &Language,
    files: &[(&str, &str)],
  ) -> Result<Self, String> {
    let mut workspace = Workspace::new(language);

    let mut opened = Vec::new();

    for (name, text) in files {
      let uri = format!("file:///{name}")
        .parse::<lsp_types::Url>()
        .map_err(|error| format!("invalid file name `{name}`: {error}"))?;

      let uri = Workspace::normalize(&uri);

      workspace.open(language, &(), &uri, text, 0);

      opened.push((uri, Rope::from_str(text)));
    }

    Ok(Self {
      files: opened,
      workspace,
    })
  }

  fn position(&self, file: usize, offset: usize) -> lsp_types::Position {
    self.files[file].1.byte_to_lsp_position(offset)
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

    let probe = Probe::new(&language, &[("foo", "baz a; qux a;")]).unwrap();

    assert_eq!(probe.completion(&language, 0, 11), ["a"]);
    assert_eq!(probe.definition(0, 11), Some((0, 4..5)));
    assert_eq!(probe.definition(0, 0), None);
    assert_eq!(probe.highlight(&language, 0, 0), Some("keyword".into()));
    assert_eq!(probe.highlight(&language, 0, 3), None);
    assert_eq!(probe.hover(&language, 0, 11), Some("bar a".into()));
    assert_eq!(probe.hover(&language, 0, 0), None);
  }
}
