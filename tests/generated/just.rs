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

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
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
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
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
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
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
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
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
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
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
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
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
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Recipe(::langue::SyntaxNode);

impl Recipe {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(49);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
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

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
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

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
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
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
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
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Dependency(::langue::SyntaxNode);

impl Dependency {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(54);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Argument(::langue::SyntaxNode);

impl Argument {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(55);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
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

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Concat(::langue::SyntaxNode);

impl Concat {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(57);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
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
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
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
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Call(::langue::SyntaxNode);

impl Call {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(60);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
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
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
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
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Backtick(::langue::SyntaxNode);

impl Backtick {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(63);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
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
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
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

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}
