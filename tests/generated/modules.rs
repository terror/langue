pub mod token {
  pub const NAME: ::langue::SyntaxKind = ::langue::SyntaxKind(18);
  pub const NUMBER: ::langue::SyntaxKind = ::langue::SyntaxKind(19);
  pub const WHITESPACE: ::langue::SyntaxKind = ::langue::SyntaxKind(20);
  pub const COMMENT: ::langue::SyntaxKind = ::langue::SyntaxKind(21);
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct File(::langue::SyntaxNode);

impl File {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(22);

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
  Function(Function),
  Let(Let),
  Module(Module),
}

impl Item {
  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    match node.kind() {
      Function::KIND => Function::cast(node).map(Self::Function),
      Let::KIND => Let::cast(node).map(Self::Let),
      Module::KIND => Module::cast(node).map(Self::Module),
      _ => None,
    }
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    match self {
      Self::Function(node) => node.syntax(),
      Self::Let(node) => node.syntax(),
      Self::Module(node) => node.syntax(),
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
pub struct Module(::langue::SyntaxNode);

impl Module {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(24);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  pub fn items(&self) -> impl Iterator<Item = Item> {
    self.0.children().filter_map(Item::cast)
  }

  #[must_use]
  pub fn name(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(18)))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Module {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Function(::langue::SyntaxNode);

impl Function {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(25);

  #[must_use]
  pub fn body(&self) -> Option<Expr> {
    self.0.children().find_map(Expr::cast)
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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(18)))
  }

  #[must_use]
  pub fn params(&self) -> Option<Params> {
    self.0.children().find_map(Params::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Function {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Params(::langue::SyntaxNode);

impl Params {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(26);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  pub fn names(&self) -> impl Iterator<Item = ::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .filter(|token| matches!(token.kind(), ::langue::SyntaxKind(18)))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Params {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Let(::langue::SyntaxNode);

impl Let {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(27);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(18)))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }

  #[must_use]
  pub fn value(&self) -> Option<Expr> {
    self.0.children().find_map(Expr::cast)
  }
}

impl ::langue::AstNode for Let {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Expr {
  Binary(Binary),
  Call(Call),
  Member(Member),
  Name(Name),
  Number(Number),
  Paren(Paren),
}

impl Expr {
  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    match node.kind() {
      Binary::KIND => Binary::cast(node).map(Self::Binary),
      Call::KIND => Call::cast(node).map(Self::Call),
      Member::KIND => Member::cast(node).map(Self::Member),
      Name::KIND => Name::cast(node).map(Self::Name),
      Number::KIND => Number::cast(node).map(Self::Number),
      Paren::KIND => Paren::cast(node).map(Self::Paren),
      _ => None,
    }
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    match self {
      Self::Binary(node) => node.syntax(),
      Self::Call(node) => node.syntax(),
      Self::Member(node) => node.syntax(),
      Self::Name(node) => node.syntax(),
      Self::Number(node) => node.syntax(),
      Self::Paren(node) => node.syntax(),
    }
  }
}

impl ::langue::AstNode for Expr {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Binary(::langue::SyntaxNode);

impl Binary {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(29);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn lhs(&self) -> Option<Expr> {
    self.0.children().find_map(Expr::cast)
  }

  #[must_use]
  pub fn op(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(13..=16)))
  }

  #[must_use]
  pub fn rhs(&self) -> Option<Expr> {
    self.0.children().filter_map(Expr::cast).nth(1)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Binary {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Call(::langue::SyntaxNode);

impl Call {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(30);

  #[must_use]
  pub fn args(&self) -> Option<Args> {
    self.0.children().find_map(Args::cast)
  }

  #[must_use]
  pub fn callee(&self) -> Option<Expr> {
    self.0.children().find_map(Expr::cast)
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

impl ::langue::AstNode for Call {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Member(::langue::SyntaxNode);

impl Member {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(31);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn member(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(18)))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }

  #[must_use]
  pub fn target(&self) -> Option<Expr> {
    self.0.children().find_map(Expr::cast)
  }
}

impl ::langue::AstNode for Member {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Name(::langue::SyntaxNode);

impl Name {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(32);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(18)))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Name {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Number(::langue::SyntaxNode);

impl Number {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(33);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn number(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(19)))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Number {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Paren(::langue::SyntaxNode);

impl Paren {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(34);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn expr(&self) -> Option<Expr> {
    self.0.children().find_map(Expr::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Paren {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Args(::langue::SyntaxNode);

impl Args {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(35);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  pub fn exprs(&self) -> impl Iterator<Item = Expr> {
    self.0.children().filter_map(Expr::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Args {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}
