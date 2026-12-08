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

  fn removal(&self, language: &Language, parse: &Parse) -> Option<Edit> {
    let root = parse.syntax();

    let node = root
      .covering_element(Indexer::text_range(&self.range)?)
      .parent()?;

    let range = Range::<usize>::from(node.text_range());

    let bindings = parse
      .bindings
      .iter()
      .filter(|(offset, _)| range.contains(offset))
      .count();

    if bindings > 1 {
      return None;
    }

    let mut editor = SyntaxEditor::new(root);

    editor.delete(NodeOrToken::Node(node));

    editor.finish(language)?.pop()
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
