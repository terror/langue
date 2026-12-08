pub mod token {
  pub const NAME: ::langue::SyntaxKind = ::langue::SyntaxKind(30);
  pub const STRING: ::langue::SyntaxKind = ::langue::SyntaxKind(31);
  pub const BACKTICK: ::langue::SyntaxKind = ::langue::SyntaxKind(32);
  pub const INDENT: ::langue::SyntaxKind = ::langue::SyntaxKind(33);
  pub const NEWLINE: ::langue::SyntaxKind = ::langue::SyntaxKind(34);
  pub const TEXT: ::langue::SyntaxKind = ::langue::SyntaxKind(35);
  pub const CONTINUATION: ::langue::SyntaxKind = ::langue::SyntaxKind(36);
  pub const DEDENT: ::langue::SyntaxKind = ::langue::SyntaxKind(37);
  pub const OPEN: ::langue::SyntaxKind = ::langue::SyntaxKind(38);
  pub const CLOSE: ::langue::SyntaxKind = ::langue::SyntaxKind(39);
  pub const WHITESPACE: ::langue::SyntaxKind = ::langue::SyntaxKind(40);
  pub const COMMENT: ::langue::SyntaxKind = ::langue::SyntaxKind(41);
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Justfile(::langue::SyntaxNode);

impl Justfile {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(42);

  pub fn aliases(&self) -> impl Iterator<Item = Alias> {
    self.0.children().filter_map(Alias::cast)
  }

  pub fn assignments(&self) -> impl Iterator<Item = Assignment> {
    self.0.children().filter_map(Assignment::cast)
  }

  pub fn attributes(&self) -> impl Iterator<Item = Attribute> {
    self.0.children().filter_map(Attribute::cast)
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  pub fn imports(&self) -> impl Iterator<Item = Import> {
    self.0.children().filter_map(Import::cast)
  }

  pub fn modules(&self) -> impl Iterator<Item = Module> {
    self.0.children().filter_map(Module::cast)
  }

  pub fn newlines(&self) -> impl Iterator<Item = ::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .filter(|token| matches!(token.kind(), ::langue::SyntaxKind(34)))
  }

  pub fn recipes(&self) -> impl Iterator<Item = Recipe> {
    self.0.children().filter_map(Recipe::cast)
  }

  pub fn settings(&self) -> impl Iterator<Item = Setting> {
    self.0.children().filter_map(Setting::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Justfile {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Alias(::langue::SyntaxNode);

impl Alias {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(43);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(30)))
  }

  #[must_use]
  pub fn newline(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(34)))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }

  #[must_use]
  pub fn target(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .filter(|token| matches!(token.kind(), ::langue::SyntaxKind(30)))
      .nth(1)
  }
}

impl ::langue::AstNode for Alias {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Assignment(::langue::SyntaxNode);

impl Assignment {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(44);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(30)))
  }

  #[must_use]
  pub fn newline(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(34)))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }

  #[must_use]
  pub fn value(&self) -> Option<Expression> {
    self.0.children().find_map(Expression::cast)
  }
}

impl ::langue::AstNode for Assignment {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Attribute(::langue::SyntaxNode);

impl Attribute {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(45);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn names(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(30)))
  }

  #[must_use]
  pub fn newline(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(34)))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Attribute {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Import(::langue::SyntaxNode);

impl Import {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(46);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn newline(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(34)))
  }

  #[must_use]
  pub fn path(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(31)))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Import {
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
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(47);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(30)))
  }

  #[must_use]
  pub fn newline(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(34)))
  }

  #[must_use]
  pub fn path(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(31)))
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
pub struct Setting(::langue::SyntaxNode);

impl Setting {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(48);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(30)))
  }

  #[must_use]
  pub fn newline(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(34)))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Setting {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Recipe(::langue::SyntaxNode);

impl Recipe {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(49);

  #[must_use]
  pub fn body(&self) -> Option<Body> {
    self.0.children().find_map(Body::cast)
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  pub fn dependencies(&self) -> impl Iterator<Item = Dependency> {
    self.0.children().filter_map(Dependency::cast)
  }

  #[must_use]
  pub fn name(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(30)))
  }

  #[must_use]
  pub fn newline(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(34)))
  }

  pub fn parameters(&self) -> impl Iterator<Item = Parameter> {
    self.0.children().filter_map(Parameter::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Recipe {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Body(::langue::SyntaxNode);

impl Body {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(50);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  pub fn continuations(&self) -> impl Iterator<Item = ::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .filter(|token| matches!(token.kind(), ::langue::SyntaxKind(36)))
  }

  #[must_use]
  pub fn dedent(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(37)))
  }

  #[must_use]
  pub fn indent(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(33)))
  }

  pub fn lines(&self) -> impl Iterator<Item = Line> {
    self.0.children().filter_map(Line::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Body {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Line(::langue::SyntaxNode);

impl Line {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(51);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  pub fn interpolations(&self) -> impl Iterator<Item = Interpolation> {
    self.0.children().filter_map(Interpolation::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }

  pub fn texts(&self) -> impl Iterator<Item = ::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .filter(|token| matches!(token.kind(), ::langue::SyntaxKind(35)))
  }
}

impl ::langue::AstNode for Line {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Interpolation(::langue::SyntaxNode);

impl Interpolation {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(52);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn close(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(39)))
  }

  #[must_use]
  pub fn expression(&self) -> Option<Expression> {
    self.0.children().find_map(Expression::cast)
  }

  #[must_use]
  pub fn open(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(38)))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Interpolation {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Parameter(::langue::SyntaxNode);

impl Parameter {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(53);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn default(&self) -> Option<Expression> {
    self.0.children().find_map(Expression::cast)
  }

  #[must_use]
  pub fn name(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(30)))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Parameter {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Dependency(::langue::SyntaxNode);

impl Dependency {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(54);

  pub fn arguments(&self) -> impl Iterator<Item = Argument> {
    self.0.children().filter_map(Argument::cast)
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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(30)))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Dependency {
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
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(55);

  #[must_use]
  pub fn backtick(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(32)))
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn expression(&self) -> Option<Expression> {
    self.0.children().find_map(Expression::cast)
  }

  #[must_use]
  pub fn name(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(30)))
  }

  #[must_use]
  pub fn string(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(31)))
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

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Expression {
  Backtick(Backtick),
  Call(Call),
  Concat(Concat),
  Conditional(Conditional),
  Group(Group),
  Join(Join),
  String(String),
  Variable(Variable),
}

impl Expression {
  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    match node.kind() {
      Backtick::KIND => Backtick::cast(node).map(Self::Backtick),
      Call::KIND => Call::cast(node).map(Self::Call),
      Concat::KIND => Concat::cast(node).map(Self::Concat),
      Conditional::KIND => Conditional::cast(node).map(Self::Conditional),
      Group::KIND => Group::cast(node).map(Self::Group),
      Join::KIND => Join::cast(node).map(Self::Join),
      String::KIND => String::cast(node).map(Self::String),
      Variable::KIND => Variable::cast(node).map(Self::Variable),
      _ => None,
    }
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    match self {
      Self::Backtick(node) => node.syntax(),
      Self::Call(node) => node.syntax(),
      Self::Concat(node) => node.syntax(),
      Self::Conditional(node) => node.syntax(),
      Self::Group(node) => node.syntax(),
      Self::Join(node) => node.syntax(),
      Self::String(node) => node.syntax(),
      Self::Variable(node) => node.syntax(),
    }
  }
}

impl ::langue::AstNode for Expression {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Concat(::langue::SyntaxNode);

impl Concat {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(57);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn lhs(&self) -> Option<Expression> {
    self.0.children().find_map(Expression::cast)
  }

  #[must_use]
  pub fn op(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(16)))
  }

  #[must_use]
  pub fn rhs(&self) -> Option<Expression> {
    self.0.children().filter_map(Expression::cast).nth(1)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Concat {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Join(::langue::SyntaxNode);

impl Join {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(58);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn lhs(&self) -> Option<Expression> {
    self.0.children().find_map(Expression::cast)
  }

  #[must_use]
  pub fn op(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(22)))
  }

  #[must_use]
  pub fn rhs(&self) -> Option<Expression> {
    self.0.children().filter_map(Expression::cast).nth(1)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Join {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Conditional(::langue::SyntaxNode);

impl Conditional {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(59);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn lhs(&self) -> Option<Expression> {
    self.0.children().find_map(Expression::cast)
  }

  #[must_use]
  pub fn op(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(24..=26)))
  }

  #[must_use]
  pub fn otherwise(&self) -> Option<Expression> {
    self.0.children().filter_map(Expression::cast).nth(3)
  }

  #[must_use]
  pub fn rhs(&self) -> Option<Expression> {
    self.0.children().filter_map(Expression::cast).nth(1)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }

  #[must_use]
  pub fn then(&self) -> Option<Expression> {
    self.0.children().filter_map(Expression::cast).nth(2)
  }
}

impl ::langue::AstNode for Conditional {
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
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(60);

  #[must_use]
  pub fn arguments(&self) -> Option<Arguments> {
    self.0.children().find_map(Arguments::cast)
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn function(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(30)))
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
pub struct Variable(::langue::SyntaxNode);

impl Variable {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(61);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(30)))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Variable {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct String(::langue::SyntaxNode);

impl String {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(62);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn string(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(31)))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for String {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Backtick(::langue::SyntaxNode);

impl Backtick {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(63);

  #[must_use]
  pub fn backtick(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(32)))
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

impl ::langue::AstNode for Backtick {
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
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(64);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn expression(&self) -> Option<Expression> {
    self.0.children().find_map(Expression::cast)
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
pub struct Arguments(::langue::SyntaxNode);

impl Arguments {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(65);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  pub fn expressions(&self) -> impl Iterator<Item = Expression> {
    self.0.children().filter_map(Expression::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Arguments {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}
