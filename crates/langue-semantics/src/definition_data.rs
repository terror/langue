use super::*;

#[derive(Clone, Debug)]
pub struct DefinitionData {
  pub kind: usize,
  pub(crate) members: Option<usize>,
  pub name: String,
  pub node: Range<usize>,
  pub range: Range<usize>,
  pub(crate) rebind: bool,
  pub scope: usize,
  pub(crate) scoped: bool,
  pub token: SyntaxKind,
  pub(crate) typed: Option<usize>,
}

impl DefinitionData {
  pub(crate) fn exported(&self, language: &Language) -> bool {
    self.scope == 0 && self.kind(language).exported
  }

  #[must_use]
  pub fn kind<'a>(&self, language: &'a Language) -> &'a Kind {
    &language.kinds[self.kind]
  }

  fn removal(&self, language: &Language, parse: &Parse) -> Option<Edit> {
    let bindings = parse
      .bindings
      .iter()
      .filter(|(offset, _)| self.node.contains(offset))
      .count();

    if bindings > 1 {
      return None;
    }

    let root = parse.syntax();

    let node = root.covering_element(Indexer::text_range(&self.node)?);

    let mut editor = SyntaxEditor::new(root);

    editor.delete(node);

    editor.finish(language)?.pop()
  }

  pub(crate) fn unused(
    &self,
    language: &Language,
    parse: &Parse,
  ) -> Diagnostic {
    let kind = &self.kind(language).name;

    let diagnostic = Diagnostic::warning(
      format!("unused {kind} `{}`", self.name),
      self.range.clone(),
    )
    .code("unused_definition")
    .tag(Tag::Unnecessary);

    match self.removal(language, parse) {
      Some(edit) => diagnostic
        .fix(format!("Remove unused {kind} `{}`", self.name), vec![edit]),
      None => diagnostic,
    }
  }

  pub(crate) fn visible(&self, language: &Language, offset: usize) -> bool {
    self.kind(language).visibility == Visibility::Hoisted
      || self.scoped
      || self.node.end <= offset
  }
}
