use super::*;

#[derive(Clone, Copy)]
pub struct Definition<'a> {
  pub(crate) id: usize,
  pub(crate) semantics: &'a Semantics<'a>,
}

impl Debug for Definition<'_> {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    f.debug_struct("Definition")
      .field("kind", &self.kind())
      .field("name", &self.name())
      .field("range", &self.range())
      .finish()
  }
}

impl PartialEq for Definition<'_> {
  fn eq(&self, other: &Self) -> bool {
    self.id == other.id && ptr::eq(self.semantics, other.semantics)
  }
}

impl<'a> Definition<'a> {
  #[must_use]
  pub fn cast<N: AstNode>(self) -> Option<N> {
    self.node().ancestors().find_map(N::cast)
  }

  pub(crate) fn data(self) -> &'a DefinitionData {
    &self.semantics.index.definitions[self.id]
  }

  #[must_use]
  pub fn kind(self) -> &'a str {
    &self.data().kind(self.semantics.language).name
  }

  #[must_use]
  pub fn name(self) -> &'a str {
    &self.data().name
  }

  #[must_use]
  pub fn node(self) -> SyntaxNode {
    self
      .token()
      .parent()
      .unwrap_or_else(|| self.semantics.root.clone())
  }

  #[must_use]
  pub fn range(self) -> Range<usize> {
    self.data().range.clone()
  }

  pub fn references(self) -> impl Iterator<Item = SyntaxToken> + 'a {
    self
      .semantics
      .index
      .references
      .iter()
      .zip(&self.semantics.bound().references)
      .filter(move |(reference, _)| reference.resolved == Some(self.id))
      .map(|(_, token)| token.clone())
  }

  #[must_use]
  pub fn token(self) -> SyntaxToken {
    TextSize::try_from(self.data().range.start)
      .ok()
      .and_then(|start| {
        self.semantics.root.token_at_offset(start).right_biased()
      })
      .unwrap_or_else(|| self.semantics.bound().definitions[self.id].clone())
  }
}
