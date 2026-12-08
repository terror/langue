pub mod token {
  pub const NAME: ::langue::SyntaxKind = ::langue::SyntaxKind(23);
  pub const NUMBER: ::langue::SyntaxKind = ::langue::SyntaxKind(24);
  pub const STRING: ::langue::SyntaxKind = ::langue::SyntaxKind(25);
  pub const WHITESPACE: ::langue::SyntaxKind = ::langue::SyntaxKind(26);
  pub const COMMENT: ::langue::SyntaxKind = ::langue::SyntaxKind(27);
}

#[must_use]
pub fn language() -> &'static ::langue::Language {
  static LANGUAGE: ::std::sync::OnceLock<::langue::Language> =
    ::std::sync::OnceLock::new();

  LANGUAGE.get_or_init(|| {
    "grammar struk;\n\nkind type: hoisted @builtin(Int | Bool | Str);\nkind field: hoisted;\nkind function: hoisted @builtin(print);\nkind parameter: sequential;\nkind variable: sequential;\n\ntoken name = /[A-Za-z_][A-Za-z0-9_]*/;\ntoken number = /[0-9]+/ @highlight(number);\ntoken string = /\"[^\"\\n]*\"/ @highlight(string);\ntrivia whitespace = /\\s+/;\ntrivia comment = /\\/\\/[^\\n]*/ @highlight(comment);\n\nProgram = Item*;\n\nItem @inline = Struct | Function;\n\nStruct @scope = 'struct' name:name @def(type, members) '{' fields:Field* '}';\n\nField = name:name @def(field) ':' Type @type ';';\n\nFunction @scope =\n  'fn' name:name @def(function, outer) '(' (params:Param (',' params:Param)*)? ')'\n  (':' returns:Type)? body:Block;\n\nParam = name:name @def(parameter) ':' Type @type;\n\nBlock @scope = '{' statements:Statement* '}';\n\nStatement @inline = Let | Return | ExprStatement;\n\nLet = 'let' name:name @def(variable) (':' Type @type)? '=' value:Expr ';';\n\nReturn = 'return' value:Expr ';';\n\nExprStatement = Expr ';';\n\nType = name:name @ref(type);\n\nExpr =\n  | Binary: lhs:Expr op:('==' | '<') rhs:Expr @prec(1, left)\n  | Binary: lhs:Expr op:('+' | '-') rhs:Expr @prec(2, left)\n  | Binary: lhs:Expr op:'*' rhs:Expr @prec(3, left)\n  | Member: target:Expr '.' field:name @ref(field, member) @prec(4, postfix)\n  | Call: callee:Expr '(' (args:Expr (',' args:Expr)*)? ')' @prec(4, postfix)\n  | Literal: type:Type @type '{' (inits:Init (',' inits:Init)*)? '}'\n  | Name: name @ref(variable | parameter | function)\n  | Number: number\n  | Str: string\n  | Bool: ('true' | 'false')\n  | Paren: '(' inner:Expr ')';\n\nInit = name:name @ref(field, in: type) ':' value:Expr;\n"
      .parse::<::langue::Language>()
      .expect("grammar is valid")
  })
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Program(::langue::SyntaxNode);

impl Program {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(28);

  #[must_use]
  pub fn build() -> ProgramBuilder {
    ProgramBuilder {
      items: Vec::new(),
    }
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  pub fn items(&self) -> impl Iterator<Item = Item> {
    self.0.children().filter_map(Item::cast)
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    let node = language().quote(template, splices, Self::cast)?;

    let text = ::langue::format_node(language(), node.syntax()).ok()?;

    language().quote(&text, &[], Self::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Program {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Program> for ::langue::SyntaxElement {
  fn from(node: Program) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct ProgramBuilder {
  items: Vec<::std::string::String>,
}

impl ProgramBuilder {
  #[must_use]
  pub fn finish(self) -> Option<Program> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    for (index, value) in self.items.into_iter().enumerate() {
      let name = format!("items{index}");

      words.push(format!("${name}"));

      splices.push((name, value));
    }

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    Program::quote(&::langue::spaced(&words), &splices)
  }

  #[must_use]
  pub fn items(mut self, items: impl IntoIterator<Item = impl Into<Item>>) -> Self {
    self
      .items
      .extend(items.into_iter().map(|value| ::langue::Splice::splice(&Into::<Item>::into(value))));
    self
  }
}

impl ::langue::Splice for Program {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! program {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Program::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Program`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Item {
  Function(Function),
  Struct(Struct),
}

impl Item {
  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    match node.kind() {
      Function::KIND => Function::cast(node).map(Self::Function),
      Struct::KIND => Struct::cast(node).map(Self::Struct),
      _ => None,
    }
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    let node = language().quote(template, splices, Self::cast)?;

    let text = ::langue::format_node(language(), node.syntax()).ok()?;

    language().quote(&text, &[], Self::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    match self {
      Self::Function(node) => node.syntax(),
      Self::Struct(node) => node.syntax(),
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

impl From<Item> for ::langue::SyntaxElement {
  fn from(node: Item) -> Self {
    node.syntax().clone().into()
  }
}

impl From<Function> for Item {
  fn from(node: Function) -> Self {
    Self::Function(node)
  }
}

impl From<Struct> for Item {
  fn from(node: Struct) -> Self {
    Self::Struct(node)
  }
}

impl ::langue::Splice for Item {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! item {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Item::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Item`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Struct(::langue::SyntaxNode);

impl Struct {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(30);

  #[must_use]
  pub fn build(
    name: impl ::langue::Splice,
  ) -> StructBuilder {
    StructBuilder {
      fields: Vec::new(),
      name: ::langue::Splice::splice(&name),
    }
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  pub fn fields(&self) -> impl Iterator<Item = Field> {
    self.0.children().filter_map(Field::cast)
  }

  #[must_use]
  pub fn name(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(23)))
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    let node = language().quote(template, splices, Self::cast)?;

    let text = ::langue::format_node(language(), node.syntax()).ok()?;

    language().quote(&text, &[], Self::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Struct {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Struct> for ::langue::SyntaxElement {
  fn from(node: Struct) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct StructBuilder {
  fields: Vec<::std::string::String>,
  name: ::std::string::String,
}

impl StructBuilder {
  #[must_use]
  pub fn fields(mut self, fields: impl IntoIterator<Item = impl Into<Field>>) -> Self {
    self
      .fields
      .extend(fields.into_iter().map(|value| ::langue::Splice::splice(&Into::<Field>::into(value))));
    self
  }

  #[must_use]
  pub fn finish(self) -> Option<Struct> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    words.push("struct".into());
    words.push("$name".into());
    splices.push(("name".into(), self.name));
    words.push("{".into());
    for (index, value) in self.fields.into_iter().enumerate() {
      let name = format!("fields{index}");

      words.push(format!("${name}"));

      splices.push((name, value));
    }
    words.push("}".into());

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    Struct::quote(&::langue::spaced(&words), &splices)
  }
}

impl ::langue::Splice for Struct {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Field(::langue::SyntaxNode);

impl Field {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(31);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(23)))
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    let node = language().quote(template, splices, Self::cast)?;

    let text = ::langue::format_node(language(), node.syntax()).ok()?;

    language().quote(&text, &[], Self::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }

  #[must_use]
  pub fn r#type(&self) -> Option<Type> {
    self.0.children().find_map(Type::cast)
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

impl From<Field> for ::langue::SyntaxElement {
  fn from(node: Field) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Field {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! field {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Field::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Field`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Function(::langue::SyntaxNode);

impl Function {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(32);

  #[must_use]
  pub fn body(&self) -> Option<Block> {
    self.0.children().find_map(Block::cast)
  }

  #[must_use]
  pub fn build(
    name: impl ::langue::Splice,
    body: impl Into<Block>,
  ) -> FunctionBuilder {
    FunctionBuilder {
      body: ::langue::Splice::splice(&Into::<Block>::into(body)),
      name: ::langue::Splice::splice(&name),
      params: Vec::new(),
      returns: None,
    }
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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(23)))
  }

  pub fn params(&self) -> impl Iterator<Item = Param> {
    self.0.children().filter_map(Param::cast)
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    let node = language().quote(template, splices, Self::cast)?;

    let text = ::langue::format_node(language(), node.syntax()).ok()?;

    language().quote(&text, &[], Self::cast)
  }

  #[must_use]
  pub fn returns(&self) -> Option<Type> {
    self.0.children().find_map(Type::cast)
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

impl From<Function> for ::langue::SyntaxElement {
  fn from(node: Function) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct FunctionBuilder {
  body: ::std::string::String,
  name: ::std::string::String,
  params: Vec<::std::string::String>,
  returns: Option<::std::string::String>,
}

impl FunctionBuilder {
  #[must_use]
  pub fn finish(self) -> Option<Function> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    words.push("fn".into());
    words.push("$name".into());
    splices.push(("name".into(), self.name));
    words.push("(".into());
    for (index, value) in self.params.into_iter().enumerate() {
      if index > 0 {
        words.push(",".into());
      }

      let name = format!("params{index}");

      words.push(format!("${name}"));

      splices.push((name, value));
    }
    words.push(")".into());
    if let Some(value) = self.returns {
      words.push(":".into());
      words.push("$returns".into());
      splices.push(("returns".into(), value));
    }
    words.push("$body".into());
    splices.push(("body".into(), self.body));

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    Function::quote(&::langue::spaced(&words), &splices)
  }

  #[must_use]
  pub fn params(mut self, params: impl IntoIterator<Item = impl Into<Param>>) -> Self {
    self
      .params
      .extend(params.into_iter().map(|value| ::langue::Splice::splice(&Into::<Param>::into(value))));
    self
  }

  #[must_use]
  pub fn returns(mut self, returns: impl Into<Type>) -> Self {
    self.returns = Some(::langue::Splice::splice(&Into::<Type>::into(returns)));
    self
  }
}

impl ::langue::Splice for Function {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! function {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Function::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Function`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Param(::langue::SyntaxNode);

impl Param {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(33);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(23)))
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    let node = language().quote(template, splices, Self::cast)?;

    let text = ::langue::format_node(language(), node.syntax()).ok()?;

    language().quote(&text, &[], Self::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }

  #[must_use]
  pub fn r#type(&self) -> Option<Type> {
    self.0.children().find_map(Type::cast)
  }
}

impl ::langue::AstNode for Param {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Param> for ::langue::SyntaxElement {
  fn from(node: Param) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Param {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! param {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Param::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Param`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Block(::langue::SyntaxNode);

impl Block {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(34);

  #[must_use]
  pub fn build() -> BlockBuilder {
    BlockBuilder {
      statements: Vec::new(),
    }
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    let node = language().quote(template, splices, Self::cast)?;

    let text = ::langue::format_node(language(), node.syntax()).ok()?;

    language().quote(&text, &[], Self::cast)
  }

  pub fn statements(&self) -> impl Iterator<Item = Statement> {
    self.0.children().filter_map(Statement::cast)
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

impl From<Block> for ::langue::SyntaxElement {
  fn from(node: Block) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct BlockBuilder {
  statements: Vec<::std::string::String>,
}

impl BlockBuilder {
  #[must_use]
  pub fn finish(self) -> Option<Block> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    words.push("{".into());
    for (index, value) in self.statements.into_iter().enumerate() {
      let name = format!("statements{index}");

      words.push(format!("${name}"));

      splices.push((name, value));
    }
    words.push("}".into());

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    Block::quote(&::langue::spaced(&words), &splices)
  }

  #[must_use]
  pub fn statements(mut self, statements: impl IntoIterator<Item = impl Into<Statement>>) -> Self {
    self
      .statements
      .extend(statements.into_iter().map(|value| ::langue::Splice::splice(&Into::<Statement>::into(value))));
    self
  }
}

impl ::langue::Splice for Block {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! block {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Block::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Block`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Statement {
  ExprStatement(ExprStatement),
  Let(Let),
  Return(Return),
}

impl Statement {
  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    match node.kind() {
      ExprStatement::KIND => ExprStatement::cast(node).map(Self::ExprStatement),
      Let::KIND => Let::cast(node).map(Self::Let),
      Return::KIND => Return::cast(node).map(Self::Return),
      _ => None,
    }
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    let node = language().quote(template, splices, Self::cast)?;

    let text = ::langue::format_node(language(), node.syntax()).ok()?;

    language().quote(&text, &[], Self::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    match self {
      Self::ExprStatement(node) => node.syntax(),
      Self::Let(node) => node.syntax(),
      Self::Return(node) => node.syntax(),
    }
  }
}

impl ::langue::AstNode for Statement {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Statement> for ::langue::SyntaxElement {
  fn from(node: Statement) -> Self {
    node.syntax().clone().into()
  }
}

impl From<ExprStatement> for Statement {
  fn from(node: ExprStatement) -> Self {
    Self::ExprStatement(node)
  }
}

impl From<Let> for Statement {
  fn from(node: Let) -> Self {
    Self::Let(node)
  }
}

impl From<Return> for Statement {
  fn from(node: Return) -> Self {
    Self::Return(node)
  }
}

impl ::langue::Splice for Statement {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! statement {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Statement::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Statement`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Let(::langue::SyntaxNode);

impl Let {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(36);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(23)))
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    let node = language().quote(template, splices, Self::cast)?;

    let text = ::langue::format_node(language(), node.syntax()).ok()?;

    language().quote(&text, &[], Self::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }

  #[must_use]
  pub fn r#type(&self) -> Option<Type> {
    self.0.children().find_map(Type::cast)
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

impl From<Let> for ::langue::SyntaxElement {
  fn from(node: Let) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Let {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Return(::langue::SyntaxNode);

impl Return {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(37);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn new(
    value: impl Into<Expr>,
  ) -> Option<Self> {
    Self::quote(
      "return $value;",
      &[
        ("value", ::langue::Splice::splice(&Into::<Expr>::into(value))),
      ],
    )
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    let node = language().quote(template, splices, Self::cast)?;

    let text = ::langue::format_node(language(), node.syntax()).ok()?;

    language().quote(&text, &[], Self::cast)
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

impl ::langue::AstNode for Return {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Return> for ::langue::SyntaxElement {
  fn from(node: Return) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Return {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct ExprStatement(::langue::SyntaxNode);

impl ExprStatement {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(38);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn expr(&self) -> Option<Expr> {
    self.0.children().find_map(Expr::cast)
  }

  #[must_use]
  pub fn new(
    expr: impl Into<Expr>,
  ) -> Option<Self> {
    Self::quote(
      "$expr;",
      &[
        ("expr", ::langue::Splice::splice(&Into::<Expr>::into(expr))),
      ],
    )
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    let node = language().quote(template, splices, Self::cast)?;

    let text = ::langue::format_node(language(), node.syntax()).ok()?;

    language().quote(&text, &[], Self::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for ExprStatement {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<ExprStatement> for ::langue::SyntaxElement {
  fn from(node: ExprStatement) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for ExprStatement {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! expr_statement {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    ExprStatement::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `ExprStatement`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Type(::langue::SyntaxNode);

impl Type {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(39);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(23)))
  }

  #[must_use]
  pub fn new(
    name: impl ::langue::Splice,
  ) -> Option<Self> {
    Self::quote(
      "$name",
      &[
        ("name", ::langue::Splice::splice(&name)),
      ],
    )
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    let node = language().quote(template, splices, Self::cast)?;

    let text = ::langue::format_node(language(), node.syntax()).ok()?;

    language().quote(&text, &[], Self::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Type {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Type> for ::langue::SyntaxElement {
  fn from(node: Type) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Type {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Expr {
  Binary(Binary),
  Bool(Bool),
  Call(Call),
  Literal(Literal),
  Member(Member),
  Name(Name),
  Number(Number),
  Paren(Paren),
  Str(Str),
}

impl Expr {
  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    match node.kind() {
      Binary::KIND => Binary::cast(node).map(Self::Binary),
      Bool::KIND => Bool::cast(node).map(Self::Bool),
      Call::KIND => Call::cast(node).map(Self::Call),
      Literal::KIND => Literal::cast(node).map(Self::Literal),
      Member::KIND => Member::cast(node).map(Self::Member),
      Name::KIND => Name::cast(node).map(Self::Name),
      Number::KIND => Number::cast(node).map(Self::Number),
      Paren::KIND => Paren::cast(node).map(Self::Paren),
      Str::KIND => Str::cast(node).map(Self::Str),
      _ => None,
    }
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    let node = language().quote(template, splices, Self::cast)?;

    let text = ::langue::format_node(language(), node.syntax()).ok()?;

    language().quote(&text, &[], Self::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    match self {
      Self::Binary(node) => node.syntax(),
      Self::Bool(node) => node.syntax(),
      Self::Call(node) => node.syntax(),
      Self::Literal(node) => node.syntax(),
      Self::Member(node) => node.syntax(),
      Self::Name(node) => node.syntax(),
      Self::Number(node) => node.syntax(),
      Self::Paren(node) => node.syntax(),
      Self::Str(node) => node.syntax(),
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

impl From<Expr> for ::langue::SyntaxElement {
  fn from(node: Expr) -> Self {
    node.syntax().clone().into()
  }
}

impl From<Binary> for Expr {
  fn from(node: Binary) -> Self {
    Self::Binary(node)
  }
}

impl From<Bool> for Expr {
  fn from(node: Bool) -> Self {
    Self::Bool(node)
  }
}

impl From<Call> for Expr {
  fn from(node: Call) -> Self {
    Self::Call(node)
  }
}

impl From<Literal> for Expr {
  fn from(node: Literal) -> Self {
    Self::Literal(node)
  }
}

impl From<Member> for Expr {
  fn from(node: Member) -> Self {
    Self::Member(node)
  }
}

impl From<Name> for Expr {
  fn from(node: Name) -> Self {
    Self::Name(node)
  }
}

impl From<Number> for Expr {
  fn from(node: Number) -> Self {
    Self::Number(node)
  }
}

impl From<Paren> for Expr {
  fn from(node: Paren) -> Self {
    Self::Paren(node)
  }
}

impl From<Str> for Expr {
  fn from(node: Str) -> Self {
    Self::Str(node)
  }
}

impl ::langue::Splice for Expr {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! expr {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Expr::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Expr`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Binary(::langue::SyntaxNode);

impl Binary {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(41);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn lhs(&self) -> Option<Expr> {
    self.0.children().find_map(Expr::cast)
  }

  #[must_use]
  pub fn new(
    lhs: impl Into<Expr>,
    op: impl ::langue::Splice,
    rhs: impl Into<Expr>,
  ) -> Option<Self> {
    Self::quote(
      "$lhs $op $rhs",
      &[
        ("lhs", ::langue::Splice::splice(&Into::<Expr>::into(lhs))),
        ("op", ::langue::Splice::splice(&op)),
        ("rhs", ::langue::Splice::splice(&Into::<Expr>::into(rhs))),
      ],
    )
  }

  #[must_use]
  pub fn op(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(15..=19)))
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    let node = language().quote(template, splices, Self::cast)?;

    let text = ::langue::format_node(language(), node.syntax()).ok()?;

    language().quote(&text, &[], Self::cast)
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

impl From<Binary> for ::langue::SyntaxElement {
  fn from(node: Binary) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Binary {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! binary {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Binary::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Binary`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Member(::langue::SyntaxNode);

impl Member {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(42);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(23)))
  }

  #[must_use]
  pub fn new(
    target: impl Into<Expr>,
    field: impl ::langue::Splice,
  ) -> Option<Self> {
    Self::quote(
      "$target.$field",
      &[
        ("target", ::langue::Splice::splice(&Into::<Expr>::into(target))),
        ("field", ::langue::Splice::splice(&field)),
      ],
    )
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    let node = language().quote(template, splices, Self::cast)?;

    let text = ::langue::format_node(language(), node.syntax()).ok()?;

    language().quote(&text, &[], Self::cast)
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

impl From<Member> for ::langue::SyntaxElement {
  fn from(node: Member) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Member {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! member {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Member::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Member`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Call(::langue::SyntaxNode);

impl Call {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(43);

  pub fn args(&self) -> impl Iterator<Item = Expr> {
    self.0.children().filter_map(Expr::cast).skip(1)
  }

  #[must_use]
  pub fn build(
    callee: impl Into<Expr>,
  ) -> CallBuilder {
    CallBuilder {
      args: Vec::new(),
      callee: ::langue::Splice::splice(&Into::<Expr>::into(callee)),
    }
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
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    let node = language().quote(template, splices, Self::cast)?;

    let text = ::langue::format_node(language(), node.syntax()).ok()?;

    language().quote(&text, &[], Self::cast)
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

impl From<Call> for ::langue::SyntaxElement {
  fn from(node: Call) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct CallBuilder {
  args: Vec<::std::string::String>,
  callee: ::std::string::String,
}

impl CallBuilder {
  #[must_use]
  pub fn args(mut self, args: impl IntoIterator<Item = impl Into<Expr>>) -> Self {
    self
      .args
      .extend(args.into_iter().map(|value| ::langue::Splice::splice(&Into::<Expr>::into(value))));
    self
  }

  #[must_use]
  pub fn finish(self) -> Option<Call> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    words.push("$callee".into());
    splices.push(("callee".into(), self.callee));
    words.push("(".into());
    for (index, value) in self.args.into_iter().enumerate() {
      if index > 0 {
        words.push(",".into());
      }

      let name = format!("args{index}");

      words.push(format!("${name}"));

      splices.push((name, value));
    }
    words.push(")".into());

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    Call::quote(&::langue::spaced(&words), &splices)
  }
}

impl ::langue::Splice for Call {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! call {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Call::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Call`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Literal(::langue::SyntaxNode);

impl Literal {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(44);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  pub fn inits(&self) -> impl Iterator<Item = Init> {
    self.0.children().filter_map(Init::cast)
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    let node = language().quote(template, splices, Self::cast)?;

    let text = ::langue::format_node(language(), node.syntax()).ok()?;

    language().quote(&text, &[], Self::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }

  #[must_use]
  pub fn r#type(&self) -> Option<Type> {
    self.0.children().find_map(Type::cast)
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

impl From<Literal> for ::langue::SyntaxElement {
  fn from(node: Literal) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Literal {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! literal {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Literal::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Literal`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Name(::langue::SyntaxNode);

impl Name {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(45);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(23)))
  }

  #[must_use]
  pub fn new(
    name: impl ::langue::Splice,
  ) -> Option<Self> {
    Self::quote(
      "$name",
      &[
        ("name", ::langue::Splice::splice(&name)),
      ],
    )
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    let node = language().quote(template, splices, Self::cast)?;

    let text = ::langue::format_node(language(), node.syntax()).ok()?;

    language().quote(&text, &[], Self::cast)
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

impl From<Name> for ::langue::SyntaxElement {
  fn from(node: Name) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Name {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! name {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Name::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Name`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Number(::langue::SyntaxNode);

impl Number {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(46);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn new(
    number: impl ::langue::Splice,
  ) -> Option<Self> {
    Self::quote(
      "$number",
      &[
        ("number", ::langue::Splice::splice(&number)),
      ],
    )
  }

  #[must_use]
  pub fn number(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(24)))
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    let node = language().quote(template, splices, Self::cast)?;

    let text = ::langue::format_node(language(), node.syntax()).ok()?;

    language().quote(&text, &[], Self::cast)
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

impl From<Number> for ::langue::SyntaxElement {
  fn from(node: Number) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Number {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! number {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Number::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Number`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Str(::langue::SyntaxNode);

impl Str {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(47);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn new(
    string: impl ::langue::Splice,
  ) -> Option<Self> {
    Self::quote(
      "$string",
      &[
        ("string", ::langue::Splice::splice(&string)),
      ],
    )
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    let node = language().quote(template, splices, Self::cast)?;

    let text = ::langue::format_node(language(), node.syntax()).ok()?;

    language().quote(&text, &[], Self::cast)
  }

  #[must_use]
  pub fn string(&self) -> Option<::langue::SyntaxToken> {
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

impl ::langue::AstNode for Str {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Str> for ::langue::SyntaxElement {
  fn from(node: Str) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Str {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! str {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Str::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Str`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Bool(::langue::SyntaxNode);

impl Bool {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(48);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    let node = language().quote(template, splices, Self::cast)?;

    let text = ::langue::format_node(language(), node.syntax()).ok()?;

    language().quote(&text, &[], Self::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Bool {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Bool> for ::langue::SyntaxElement {
  fn from(node: Bool) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Bool {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! bool {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Bool::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Bool`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Paren(::langue::SyntaxNode);

impl Paren {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(49);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn inner(&self) -> Option<Expr> {
    self.0.children().find_map(Expr::cast)
  }

  #[must_use]
  pub fn new(
    inner: impl Into<Expr>,
  ) -> Option<Self> {
    Self::quote(
      "($inner)",
      &[
        ("inner", ::langue::Splice::splice(&Into::<Expr>::into(inner))),
      ],
    )
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    let node = language().quote(template, splices, Self::cast)?;

    let text = ::langue::format_node(language(), node.syntax()).ok()?;

    language().quote(&text, &[], Self::cast)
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

impl From<Paren> for ::langue::SyntaxElement {
  fn from(node: Paren) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Paren {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! paren {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Paren::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Paren`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Init(::langue::SyntaxNode);

impl Init {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(50);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(23)))
  }

  #[must_use]
  pub fn new(
    name: impl ::langue::Splice,
    value: impl Into<Expr>,
  ) -> Option<Self> {
    Self::quote(
      "$name: $value",
      &[
        ("name", ::langue::Splice::splice(&name)),
        ("value", ::langue::Splice::splice(&Into::<Expr>::into(value))),
      ],
    )
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    let node = language().quote(template, splices, Self::cast)?;

    let text = ::langue::format_node(language(), node.syntax()).ok()?;

    language().quote(&text, &[], Self::cast)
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

impl ::langue::AstNode for Init {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Init> for ::langue::SyntaxElement {
  fn from(node: Init) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Init {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! init {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Init::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Init`"))
  };
}
