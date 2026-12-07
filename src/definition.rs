use super::*;

#[derive(Debug)]
pub(crate) struct Definition {
  pub(crate) kind: usize,
  pub(crate) name: String,
  pub(crate) node: Range<usize>,
  pub(crate) range: Range<usize>,
  pub(crate) scope: usize,
  pub(crate) token: SyntaxKind,
}

impl Definition {
  pub(crate) fn kind<'a>(&self, language: &'a Language) -> &'a Kind {
    &language.kinds[self.kind]
  }

  pub(crate) fn visible(&self, language: &Language, offset: usize) -> bool {
    self.kind(language).visibility == Visibility::Hoisted
      || self.node.end <= offset
  }
}
