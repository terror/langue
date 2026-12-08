use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Import {
  pub path: String,
  pub range: Range<usize>,
}

impl Import {
  #[must_use]
  pub fn content(&self) -> Range<usize> {
    if self.path.len() + 2 == self.range.len() {
      self.range.start + 1..self.range.end - 1
    } else {
      self.range.clone()
    }
  }

  #[must_use]
  pub fn extent(
    &self,
    language: &Language,
    parse: &Parse,
  ) -> Option<Range<usize>> {
    let node = parse
      .syntax()
      .covering_element(Indexer::text_range(&self.range)?)
      .parent()?;

    let mut tokens = node
      .descendants_with_tokens()
      .filter_map(NodeOrToken::into_token)
      .filter(|token| !language.trivia(token.kind()));

    let first = tokens.next()?;

    let last = tokens.last().unwrap_or_else(|| first.clone());

    Some(first.text_range().start().into()..last.text_range().end().into())
  }

  pub(crate) fn node(&self, parse: &Parse) -> Option<SyntaxNode> {
    let node = parse
      .syntax()
      .covering_element(Indexer::text_range(&self.range)?)
      .parent()?;

    let range = Range::<usize>::from(node.text_range());

    let bindings = parse
      .bindings
      .iter()
      .filter(|(offset, _)| range.contains(offset))
      .count();

    (bindings <= 1).then_some(node)
  }

  fn removal(&self, language: &Language, parse: &Parse) -> Option<Edit> {
    let mut editor = SyntaxEditor::new(parse.syntax());

    editor.delete(NodeOrToken::Node(self.node(parse)?));

    editor.finish(language)?.pop()
  }

  #[must_use]
  pub fn sampled(language: &Language) -> Option<(String, Range<usize>)> {
    let (samples, _) = Sampler::new(language, 0, 8).cover();

    samples.iter().find_map(|sample| {
      let parse = language.parse(sample);

      Index::new(language, &parse)
        .imports
        .first()?
        .template(language, &parse, sample)
    })
  }

  #[must_use]
  pub fn template(
    &self,
    language: &Language,
    parse: &Parse,
    text: &str,
  ) -> Option<(String, Range<usize>)> {
    let range = self.extent(language, parse)?;

    let content = self.content();

    Some((
      text.get(range.clone())?.to_owned(),
      content.start - range.start..content.end - range.start,
    ))
  }

  pub(crate) fn unresolved(&self, parse: &Parse) -> Diagnostic {
    let text = Indexer::text_range(&self.range).map_or_else(
      || self.path.clone(),
      |range| parse.syntax().covering_element(range).to_string(),
    );

    Diagnostic::new(format!("unresolved import {text}"), self.range.clone())
      .code("unresolved_import")
  }

  pub(crate) fn unused(
    &self,
    language: &Language,
    parse: &Parse,
  ) -> Diagnostic {
    let diagnostic = Diagnostic::warning(
      format!("unused import `{}`", self.path),
      self.range.clone(),
    )
    .code("unused_import")
    .tag(Tag::Unnecessary);

    match self.removal(language, parse) {
      Some(edit) => diagnostic
        .fix(format!("Remove unused import `{}`", self.path), vec![edit]),
      None => diagnostic,
    }
  }
}
