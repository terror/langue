pub mod token {
  pub const NAME: ::langue::SyntaxKind = ::langue::SyntaxKind(50);
  pub const NUMBER: ::langue::SyntaxKind = ::langue::SyntaxKind(51);
  pub const STRING: ::langue::SyntaxKind = ::langue::SyntaxKind(52);
  pub const WHITESPACE: ::langue::SyntaxKind = ::langue::SyntaxKind(53);
  pub const COMMENT: ::langue::SyntaxKind = ::langue::SyntaxKind(54);
}

pub type Chunk = Block;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Block(::langue::SyntaxNode);

impl Block {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(56);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn r#return(&self) -> Option<Return> {
    self.0.children().find_map(Return::cast)
  }

  pub fn stats(&self) -> impl Iterator<Item = Stat> {
    self.0.children().filter_map(Stat::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Block {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Stat {
  Break(Break),
  Do(Do),
  ExprStat(ExprStat),
  For(For),
  Function(Function),
  If(If),
  Local(Local),
  LocalFunction(LocalFunction),
  Repeat(Repeat),
  While(While),
}

impl Stat {
  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    match node.kind() {
      Break::KIND => Break::cast(node).map(Self::Break),
      Do::KIND => Do::cast(node).map(Self::Do),
      ExprStat::KIND => ExprStat::cast(node).map(Self::ExprStat),
      For::KIND => For::cast(node).map(Self::For),
      Function::KIND => Function::cast(node).map(Self::Function),
      If::KIND => If::cast(node).map(Self::If),
      Local::KIND => Local::cast(node).map(Self::Local),
      LocalFunction::KIND => LocalFunction::cast(node).map(Self::LocalFunction),
      Repeat::KIND => Repeat::cast(node).map(Self::Repeat),
      While::KIND => While::cast(node).map(Self::While),
      _ => None,
    }
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    match self {
      Self::Break(node) => node.syntax(),
      Self::Do(node) => node.syntax(),
      Self::ExprStat(node) => node.syntax(),
      Self::For(node) => node.syntax(),
      Self::Function(node) => node.syntax(),
      Self::If(node) => node.syntax(),
      Self::Local(node) => node.syntax(),
      Self::LocalFunction(node) => node.syntax(),
      Self::Repeat(node) => node.syntax(),
      Self::While(node) => node.syntax(),
    }
  }
}

impl ::langue::AstNode for Stat {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Local(::langue::SyntaxNode);

impl Local {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(58);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn names(&self) -> Option<NameList> {
    self.0.children().find_map(NameList::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }

  #[must_use]
  pub fn values(&self) -> Option<ExprList> {
    self.0.children().find_map(ExprList::cast)
  }
}

impl ::langue::AstNode for Local {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct LocalFunction(::langue::SyntaxNode);

impl LocalFunction {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(59);

  #[must_use]
  pub fn body(&self) -> Option<FuncBody> {
    self.0.children().find_map(FuncBody::cast)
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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(50)))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for LocalFunction {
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
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(60);

  #[must_use]
  pub fn body(&self) -> Option<FuncBody> {
    self.0.children().find_map(FuncBody::cast)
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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(50)))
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
pub struct FuncBody(::langue::SyntaxNode);

impl FuncBody {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(61);

  #[must_use]
  pub fn body(&self) -> Option<Block> {
    self.0.children().find_map(Block::cast)
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn params(&self) -> Option<ParamList> {
    self.0.children().find_map(ParamList::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for FuncBody {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct ParamList(::langue::SyntaxNode);

impl ParamList {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(62);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn name_list(&self) -> Option<NameList> {
    self.0.children().find_map(NameList::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for ParamList {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct If(::langue::SyntaxNode);

impl If {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(63);

  #[must_use]
  pub fn body(&self) -> Option<Block> {
    self.0.children().find_map(Block::cast)
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn condition(&self) -> Option<Expr> {
    self.0.children().find_map(Expr::cast)
  }

  #[must_use]
  pub fn r#else(&self) -> Option<Else> {
    self.0.children().find_map(Else::cast)
  }

  pub fn else_ifs(&self) -> impl Iterator<Item = ElseIf> {
    self.0.children().filter_map(ElseIf::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for If {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct ElseIf(::langue::SyntaxNode);

impl ElseIf {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(64);

  #[must_use]
  pub fn body(&self) -> Option<Block> {
    self.0.children().find_map(Block::cast)
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn condition(&self) -> Option<Expr> {
    self.0.children().find_map(Expr::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for ElseIf {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Else(::langue::SyntaxNode);

impl Else {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(65);

  #[must_use]
  pub fn body(&self) -> Option<Block> {
    self.0.children().find_map(Block::cast)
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

impl ::langue::AstNode for Else {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct While(::langue::SyntaxNode);

impl While {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(66);

  #[must_use]
  pub fn body(&self) -> Option<Block> {
    self.0.children().find_map(Block::cast)
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn condition(&self) -> Option<Expr> {
    self.0.children().find_map(Expr::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for While {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Repeat(::langue::SyntaxNode);

impl Repeat {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(67);

  #[must_use]
  pub fn body(&self) -> Option<Block> {
    self.0.children().find_map(Block::cast)
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn condition(&self) -> Option<Expr> {
    self.0.children().find_map(Expr::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Repeat {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct For(::langue::SyntaxNode);

impl For {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(68);

  #[must_use]
  pub fn body(&self) -> Option<Block> {
    self.0.children().find_map(Block::cast)
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn iterators(&self) -> Option<ExprList> {
    self.0.children().find_map(ExprList::cast)
  }

  #[must_use]
  pub fn names(&self) -> Option<NameList> {
    self.0.children().find_map(NameList::cast)
  }

  #[must_use]
  pub fn start(&self) -> Option<Expr> {
    self.0.children().find_map(Expr::cast)
  }

  #[must_use]
  pub fn step(&self) -> Option<Expr> {
    self.0.children().filter_map(Expr::cast).nth(2)
  }

  #[must_use]
  pub fn stop(&self) -> Option<Expr> {
    self.0.children().filter_map(Expr::cast).nth(1)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for For {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Do(::langue::SyntaxNode);

impl Do {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(69);

  #[must_use]
  pub fn body(&self) -> Option<Block> {
    self.0.children().find_map(Block::cast)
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

impl ::langue::AstNode for Do {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Break(::langue::SyntaxNode);

impl Break {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(70);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Break {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct ExprStat(::langue::SyntaxNode);

impl ExprStat {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(71);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }

  #[must_use]
  pub fn targets(&self) -> Option<ExprList> {
    self.0.children().find_map(ExprList::cast)
  }

  #[must_use]
  pub fn values(&self) -> Option<ExprList> {
    self.0.children().filter_map(ExprList::cast).nth(1)
  }
}

impl ::langue::AstNode for ExprStat {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Return(::langue::SyntaxNode);

impl Return {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(72);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }

  #[must_use]
  pub fn values(&self) -> Option<ExprList> {
    self.0.children().find_map(ExprList::cast)
  }
}

impl ::langue::AstNode for Return {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct NameList(::langue::SyntaxNode);

impl NameList {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(73);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  pub fn names(&self) -> impl Iterator<Item = ::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .filter(|token| matches!(token.kind(), ::langue::SyntaxKind(50)))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for NameList {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct ExprList(::langue::SyntaxNode);

impl ExprList {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(74);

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

impl ::langue::AstNode for ExprList {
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
  False(False),
  Index(Index),
  Lambda(Lambda),
  Member(Member),
  Method(Method),
  Name(Name),
  Nil(Nil),
  Number(Number),
  Paren(Paren),
  String(String),
  Table(Table),
  True(True),
  Unary(Unary),
  Vararg(Vararg),
}

impl Expr {
  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    match node.kind() {
      Binary::KIND => Binary::cast(node).map(Self::Binary),
      Call::KIND => Call::cast(node).map(Self::Call),
      False::KIND => False::cast(node).map(Self::False),
      Index::KIND => Index::cast(node).map(Self::Index),
      Lambda::KIND => Lambda::cast(node).map(Self::Lambda),
      Member::KIND => Member::cast(node).map(Self::Member),
      Method::KIND => Method::cast(node).map(Self::Method),
      Name::KIND => Name::cast(node).map(Self::Name),
      Nil::KIND => Nil::cast(node).map(Self::Nil),
      Number::KIND => Number::cast(node).map(Self::Number),
      Paren::KIND => Paren::cast(node).map(Self::Paren),
      String::KIND => String::cast(node).map(Self::String),
      Table::KIND => Table::cast(node).map(Self::Table),
      True::KIND => True::cast(node).map(Self::True),
      Unary::KIND => Unary::cast(node).map(Self::Unary),
      Vararg::KIND => Vararg::cast(node).map(Self::Vararg),
      _ => None,
    }
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    match self {
      Self::Binary(node) => node.syntax(),
      Self::Call(node) => node.syntax(),
      Self::False(node) => node.syntax(),
      Self::Index(node) => node.syntax(),
      Self::Lambda(node) => node.syntax(),
      Self::Member(node) => node.syntax(),
      Self::Method(node) => node.syntax(),
      Self::Name(node) => node.syntax(),
      Self::Nil(node) => node.syntax(),
      Self::Number(node) => node.syntax(),
      Self::Paren(node) => node.syntax(),
      Self::String(node) => node.syntax(),
      Self::Table(node) => node.syntax(),
      Self::True(node) => node.syntax(),
      Self::Unary(node) => node.syntax(),
      Self::Vararg(node) => node.syntax(),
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
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(76);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(26..=39 | 42)))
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
pub struct Unary(::langue::SyntaxNode);

impl Unary {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(77);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn op(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(36 | 40..=41)))
  }

  #[must_use]
  pub fn operand(&self) -> Option<Expr> {
    self.0.children().find_map(Expr::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Unary {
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
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(78);

  #[must_use]
  pub fn args(&self) -> Option<ExprList> {
    self.0.children().find_map(ExprList::cast)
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
pub struct Method(::langue::SyntaxNode);

impl Method {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(79);

  #[must_use]
  pub fn args(&self) -> Option<ExprList> {
    self.0.children().find_map(ExprList::cast)
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn method(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(50)))
  }

  #[must_use]
  pub fn receiver(&self) -> Option<Expr> {
    self.0.children().find_map(Expr::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Method {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Index(::langue::SyntaxNode);

impl Index {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(80);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn key(&self) -> Option<Expr> {
    self.0.children().filter_map(Expr::cast).nth(1)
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

impl ::langue::AstNode for Index {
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
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(81);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn field(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(50)))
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
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(82);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(50)))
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
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(83);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(51)))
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
pub struct String(::langue::SyntaxNode);

impl String {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(84);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(52)))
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
pub struct Nil(::langue::SyntaxNode);

impl Nil {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(85);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Nil {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct True(::langue::SyntaxNode);

impl True {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(86);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for True {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct False(::langue::SyntaxNode);

impl False {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(87);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for False {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Vararg(::langue::SyntaxNode);

impl Vararg {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(88);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Vararg {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Lambda(::langue::SyntaxNode);

impl Lambda {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(89);

  #[must_use]
  pub fn body(&self) -> Option<FuncBody> {
    self.0.children().find_map(FuncBody::cast)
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

impl ::langue::AstNode for Lambda {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Table(::langue::SyntaxNode);

impl Table {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(90);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn fields(&self) -> Option<FieldList> {
    self.0.children().find_map(FieldList::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Table {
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
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(91);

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
pub struct FieldList(::langue::SyntaxNode);

impl FieldList {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(92);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  pub fn fields(&self) -> impl Iterator<Item = Field> {
    self.0.children().filter_map(Field::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for FieldList {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Field {
  Computed(Computed),
  Keyed(Keyed),
  Positional(Positional),
}

impl Field {
  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    match node.kind() {
      Computed::KIND => Computed::cast(node).map(Self::Computed),
      Keyed::KIND => Keyed::cast(node).map(Self::Keyed),
      Positional::KIND => Positional::cast(node).map(Self::Positional),
      _ => None,
    }
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    match self {
      Self::Computed(node) => node.syntax(),
      Self::Keyed(node) => node.syntax(),
      Self::Positional(node) => node.syntax(),
    }
  }
}

impl ::langue::AstNode for Field {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Computed(::langue::SyntaxNode);

impl Computed {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(94);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn key(&self) -> Option<Expr> {
    self.0.children().find_map(Expr::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }

  #[must_use]
  pub fn value(&self) -> Option<Expr> {
    self.0.children().filter_map(Expr::cast).nth(1)
  }
}

impl ::langue::AstNode for Computed {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Keyed(::langue::SyntaxNode);

impl Keyed {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(95);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn key(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(50)))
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

impl ::langue::AstNode for Keyed {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Positional(::langue::SyntaxNode);

impl Positional {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(96);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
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

impl ::langue::AstNode for Positional {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}
