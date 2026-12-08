pub mod token {
  pub const NAME: ::langue::SyntaxKind = ::langue::SyntaxKind(21);
  pub const ANNOTATION: ::langue::SyntaxKind = ::langue::SyntaxKind(22);
  pub const ANNOTATION_CALL: ::langue::SyntaxKind = ::langue::SyntaxKind(23);
  pub const LITERAL: ::langue::SyntaxKind = ::langue::SyntaxKind(24);
  pub const REGEX: ::langue::SyntaxKind = ::langue::SyntaxKind(25);
  pub const NUMBER: ::langue::SyntaxKind = ::langue::SyntaxKind(26);
  pub const WHITESPACE: ::langue::SyntaxKind = ::langue::SyntaxKind(27);
  pub const COMMENT: ::langue::SyntaxKind = ::langue::SyntaxKind(28);
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct File(::langue::SyntaxNode);

impl File {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(29);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn header(&self) -> Option<Header> {
    self.0.children().find_map(Header::cast)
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
pub struct Header(::langue::SyntaxNode);

impl Header {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(30);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(21)))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Header {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Item {
  Indent(Indent),
  Kind(Kind),
  Mode(Mode),
  Rule(Rule),
  Token(Token),
}

impl Item {
  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    match node.kind() {
      Indent::KIND => Indent::cast(node).map(Self::Indent),
      Kind::KIND => Kind::cast(node).map(Self::Kind),
      Mode::KIND => Mode::cast(node).map(Self::Mode),
      Rule::KIND => Rule::cast(node).map(Self::Rule),
      Token::KIND => Token::cast(node).map(Self::Token),
      _ => None,
    }
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    match self {
      Self::Indent(node) => node.syntax(),
      Self::Kind(node) => node.syntax(),
      Self::Mode(node) => node.syntax(),
      Self::Rule(node) => node.syntax(),
      Self::Token(node) => node.syntax(),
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
pub struct Indent(::langue::SyntaxNode);

impl Indent {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(32);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }

  #[must_use]
  pub fn width(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(26)))
  }
}

impl ::langue::AstNode for Indent {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Kind(::langue::SyntaxNode);

impl Kind {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(33);

  pub fn annotations(&self) -> impl Iterator<Item = Annotation> {
    self.0.children().filter_map(Annotation::cast)
  }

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(21)))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }

  #[must_use]
  pub fn visibility(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(8..=9)))
  }
}

impl ::langue::AstNode for Kind {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Mode(::langue::SyntaxNode);

impl Mode {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(34);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(21)))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Mode {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Token(::langue::SyntaxNode);

impl Token {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(35);

  pub fn annotations(&self) -> impl Iterator<Item = Annotation> {
    self.0.children().filter_map(Annotation::cast)
  }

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(21)))
  }

  #[must_use]
  pub fn regex(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(25)))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Token {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Rule(::langue::SyntaxNode);

impl Rule {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(36);

  pub fn alternatives(&self) -> impl Iterator<Item = Alternative> {
    self.0.children().filter_map(Alternative::cast)
  }

  pub fn annotations(&self) -> impl Iterator<Item = Annotation> {
    self.0.children().filter_map(Annotation::cast)
  }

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(21)))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Rule {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Alternative(::langue::SyntaxNode);

impl Alternative {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(37);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  pub fn elements(&self) -> impl Iterator<Item = Element> {
    self.0.children().filter_map(Element::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Alternative {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Element(::langue::SyntaxNode);

impl Element {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(38);

  pub fn annotations(&self) -> impl Iterator<Item = Annotation> {
    self.0.children().filter_map(Annotation::cast)
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn item(&self) -> Option<Primary> {
    self.0.children().find_map(Primary::cast)
  }

  pub fn names(&self) -> impl Iterator<Item = ::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .filter(|token| matches!(token.kind(), ::langue::SyntaxKind(21)))
  }

  #[must_use]
  pub fn operator(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(15..=17)))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Element {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Primary {
  Group(Group),
  Literal(Literal),
  Reference(Reference),
}

impl Primary {
  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    match node.kind() {
      Group::KIND => Group::cast(node).map(Self::Group),
      Literal::KIND => Literal::cast(node).map(Self::Literal),
      Reference::KIND => Reference::cast(node).map(Self::Reference),
      _ => None,
    }
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    match self {
      Self::Group(node) => node.syntax(),
      Self::Literal(node) => node.syntax(),
      Self::Reference(node) => node.syntax(),
    }
  }
}

impl ::langue::AstNode for Primary {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Reference(::langue::SyntaxNode);

impl Reference {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(40);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(21)))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Reference {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Literal(::langue::SyntaxNode);

impl Literal {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(41);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn literal(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(24)))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Literal {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Group(::langue::SyntaxNode);

impl Group {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(42);

  pub fn alternatives(&self) -> impl Iterator<Item = Alternative> {
    self.0.children().filter_map(Alternative::cast)
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Group {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Annotation(::langue::SyntaxNode);

impl Annotation {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(43);

  #[must_use]
  pub fn annotation(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(22)))
  }

  #[must_use]
  pub fn annotation_call(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(23)))
  }

  pub fn arguments(&self) -> impl Iterator<Item = Argument> {
    self.0.children().filter_map(Argument::cast)
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Annotation {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Argument(::langue::SyntaxNode);

impl Argument {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(44);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Argument {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}
