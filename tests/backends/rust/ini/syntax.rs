pub mod token {
  pub const NAME: ::langue::SyntaxKind = ::langue::SyntaxKind(5);
  pub const EQUALS: ::langue::SyntaxKind = ::langue::SyntaxKind(6);
  pub const TEXT: ::langue::SyntaxKind = ::langue::SyntaxKind(7);
  pub const END: ::langue::SyntaxKind = ::langue::SyntaxKind(8);
  pub const WHITESPACE: ::langue::SyntaxKind = ::langue::SyntaxKind(9);
  pub const BLANK: ::langue::SyntaxKind = ::langue::SyntaxKind(10);
  pub const COMMENT: ::langue::SyntaxKind = ::langue::SyntaxKind(11);
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct File(::langue::SyntaxNode);

impl File {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(12);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  pub fn items(&self) -> impl Iterator<Item = Item> {
    self.0.children().filter_map(Item::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for File {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Item {
  Property(Property),
  Section(Section),
}

impl Item {
  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    match node.kind() {
      Property::KIND => Property::cast(node).map(Self::Property),
      Section::KIND => Section::cast(node).map(Self::Section),
      _ => None,
    }
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    match self {
      Self::Property(node) => node.syntax(),
      Self::Section(node) => node.syntax(),
    }
  }
}

impl ::langue::AstNode for Item {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Section(::langue::SyntaxNode);

impl Section {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(14);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn name(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(5)))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Section {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Property(::langue::SyntaxNode);

impl Property {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(15);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn end(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(8)))
  }

  #[must_use]
  pub fn equals(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(6)))
  }

  #[must_use]
  pub fn key(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(5)))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }

  #[must_use]
  pub fn value(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(7)))
  }
}

impl ::langue::AstNode for Property {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}
