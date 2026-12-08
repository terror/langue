pub mod token {
  pub const NAME: ::langue::SyntaxKind = ::langue::SyntaxKind(50);
  pub const NUMBER: ::langue::SyntaxKind = ::langue::SyntaxKind(51);
  pub const STRING: ::langue::SyntaxKind = ::langue::SyntaxKind(52);
  pub const WHITESPACE: ::langue::SyntaxKind = ::langue::SyntaxKind(53);
  pub const COMMENT: ::langue::SyntaxKind = ::langue::SyntaxKind(54);
}

#[must_use]
pub fn language() -> &'static ::langue::Language {
  static LANGUAGE: ::std::sync::OnceLock<::langue::Language> =
    ::std::sync::OnceLock::new();

  LANGUAGE.get_or_init(|| {
    "grammar lua;\n\nkind function: hoisted @builtin(\n  assert | error | getmetatable | ipairs | next | pairs | pcall | print\n  | rawequal | rawget | rawlen | rawset | require | select | setmetatable\n  | tonumber | tostring | type | xpcall\n);\nkind variable: sequential @builtin(\n  _G | _VERSION | coroutine | debug | io | math | os | package | string | table\n  | utf8\n);\n\ntoken name = /[A-Za-z_][A-Za-z0-9_]*/;\ntoken number = /[0-9]+(\\.[0-9]+)?/ @highlight(number);\ntoken string = /\"([^\"\\\\]|\\\\.)*\"/ @highlight(string);\ntrivia whitespace = /\\s+/;\ntrivia comment = /--[^\\n]*/ @highlight(comment);\n\nChunk @inline = Block;\nBlock @scope = Stat* Return?;\n\nStat @inline =\n  | Local\n  | LocalFunction\n  | Function\n  | If\n  | While\n  | Repeat\n  | For\n  | Do\n  | Break\n  | ExprStat\n  | ';';\n\nLocal = 'local' names:NameList ('=' values:ExprList)?;\nLocalFunction = 'local' 'function' name:name @def(function) body:FuncBody;\nFunction =\n  'function' name:name @def(function) ('.' name)* (':' name)? body:FuncBody;\nFuncBody @scope = '(' params:ParamList? ')' body:Block 'end';\nParamList = NameList (',' '...')? | '...';\nIf = 'if' condition:Expr 'then' body:Block ElseIf* Else? 'end';\nElseIf = 'elseif' condition:Expr 'then' body:Block;\nElse = 'else' body:Block;\nWhile = 'while' condition:Expr 'do' body:Block 'end';\nRepeat = 'repeat' body:Block 'until' condition:Expr;\nFor @scope =\n  'for' names:NameList\n  ('=' start:Expr ',' stop:Expr (',' step:Expr)? | 'in' iterators:ExprList)\n  'do' body:Block 'end';\nDo = 'do' body:Block 'end';\nBreak = 'break';\nExprStat = targets:ExprList ('=' values:ExprList)?;\nReturn = 'return' values:ExprList? ';'?;\n\nNameList = name @def(variable) (',' name @def(variable))*;\nExprList = Expr (',' Expr)*;\n\nExpr =\n  | Binary: lhs:Expr op:'or' rhs:Expr @prec(1, left)\n  | Binary: lhs:Expr op:'and' rhs:Expr @prec(2, left)\n  | Binary: lhs:Expr op:('<' | '>' | '<=' | '>=' | '==' | '~=') rhs:Expr @prec(3, left)\n  | Binary: lhs:Expr op:'..' rhs:Expr @prec(4, right)\n  | Binary: lhs:Expr op:('+' | '-') rhs:Expr @prec(5, left)\n  | Binary: lhs:Expr op:('*' | '/' | '%') rhs:Expr @prec(6, left)\n  | Unary: op:('not' | '-' | '#') operand:Expr @prec(7, prefix)\n  | Binary: lhs:Expr op:'^' rhs:Expr @prec(8, right)\n  | Call: callee:Expr '(' args:ExprList? ')' @prec(9, postfix)\n  | Method: receiver:Expr ':' method:name '(' args:ExprList? ')' @prec(9, postfix)\n  | Index: target:Expr '[' key:Expr ']' @prec(9, postfix)\n  | Member: target:Expr '.' field:name @prec(9, postfix)\n  | Name: name @ref(function | variable)\n  | Number: number\n  | String: string\n  | Nil: 'nil'\n  | True: 'true'\n  | False: 'false'\n  | Vararg: '...'\n  | Lambda: 'function' body:FuncBody\n  | Table: '{' fields:FieldList? '}'\n  | Paren: '(' Expr ')';\n\nFieldList = Field (',' Field)*;\nField =\n  | Computed: '[' key:Expr ']' '=' value:Expr\n  | Keyed: key:name '=' value:Expr\n  | Positional: value:Expr;\n"
      .parse::<::langue::Language>()
      .expect("grammar is valid")
  })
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
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    let node = language().quote(template, splices, Self::cast)?;

    let text = ::langue::format_node(language(), node.syntax()).ok()?;

    language().quote(&text, &[], Self::cast)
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

impl From<Block> for ::langue::SyntaxElement {
  fn from(node: Block) -> Self {
    node.syntax().clone().into()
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

impl From<Stat> for ::langue::SyntaxElement {
  fn from(node: Stat) -> Self {
    node.syntax().clone().into()
  }
}

impl From<Break> for Stat {
  fn from(node: Break) -> Self {
    Self::Break(node)
  }
}

impl From<Do> for Stat {
  fn from(node: Do) -> Self {
    Self::Do(node)
  }
}

impl From<ExprStat> for Stat {
  fn from(node: ExprStat) -> Self {
    Self::ExprStat(node)
  }
}

impl From<For> for Stat {
  fn from(node: For) -> Self {
    Self::For(node)
  }
}

impl From<Function> for Stat {
  fn from(node: Function) -> Self {
    Self::Function(node)
  }
}

impl From<If> for Stat {
  fn from(node: If) -> Self {
    Self::If(node)
  }
}

impl From<Local> for Stat {
  fn from(node: Local) -> Self {
    Self::Local(node)
  }
}

impl From<LocalFunction> for Stat {
  fn from(node: LocalFunction) -> Self {
    Self::LocalFunction(node)
  }
}

impl From<Repeat> for Stat {
  fn from(node: Repeat) -> Self {
    Self::Repeat(node)
  }
}

impl From<While> for Stat {
  fn from(node: While) -> Self {
    Self::While(node)
  }
}

impl ::langue::Splice for Stat {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! stat {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Stat::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Stat`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Local(::langue::SyntaxNode);

impl Local {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(58);

  #[must_use]
  pub fn build(
    names: impl Into<NameList>,
  ) -> LocalBuilder {
    LocalBuilder {
      names: ::langue::Splice::splice(&Into::<NameList>::into(names)),
      values: None,
    }
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn names(&self) -> Option<NameList> {
    self.0.children().find_map(NameList::cast)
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

impl From<Local> for ::langue::SyntaxElement {
  fn from(node: Local) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct LocalBuilder {
  names: ::std::string::String,
  values: Option<::std::string::String>,
}

impl LocalBuilder {
  #[must_use]
  pub fn finish(self) -> Option<Local> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    words.push("local".into());
    words.push("$names".into());
    splices.push(("names".into(), self.names));
    if let Some(value) = self.values {
      words.push("=".into());
      words.push("$values".into());
      splices.push(("values".into(), value));
    }

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    Local::quote(&::langue::spaced(&words), &splices)
  }

  #[must_use]
  pub fn values(mut self, values: impl Into<ExprList>) -> Self {
    self.values = Some(::langue::Splice::splice(&Into::<ExprList>::into(values)));
    self
  }
}

impl ::langue::Splice for Local {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! local {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Local::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Local`"))
  };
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
  pub fn new(
    name: impl ::langue::Splice,
    body: impl Into<FuncBody>,
  ) -> Option<Self> {
    Self::quote(
      "local function $name $body",
      &[
        ("name", ::langue::Splice::splice(&name)),
        ("body", ::langue::Splice::splice(&Into::<FuncBody>::into(body))),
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

impl ::langue::AstNode for LocalFunction {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<LocalFunction> for ::langue::SyntaxElement {
  fn from(node: LocalFunction) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for LocalFunction {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! local_function {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    LocalFunction::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `LocalFunction`"))
  };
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
pub struct FuncBody(::langue::SyntaxNode);

impl FuncBody {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(61);

  #[must_use]
  pub fn body(&self) -> Option<Block> {
    self.0.children().find_map(Block::cast)
  }

  #[must_use]
  pub fn build(
    body: impl Into<Block>,
  ) -> FuncBodyBuilder {
    FuncBodyBuilder {
      body: ::langue::Splice::splice(&Into::<Block>::into(body)),
      params: None,
    }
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

impl ::langue::AstNode for FuncBody {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<FuncBody> for ::langue::SyntaxElement {
  fn from(node: FuncBody) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct FuncBodyBuilder {
  body: ::std::string::String,
  params: Option<::std::string::String>,
}

impl FuncBodyBuilder {
  #[must_use]
  pub fn finish(self) -> Option<FuncBody> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    words.push("(".into());
    if let Some(value) = self.params {
      words.push("$params".into());
      splices.push(("params".into(), value));
    }
    words.push(")".into());
    words.push("$body".into());
    splices.push(("body".into(), self.body));
    words.push("end".into());

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    FuncBody::quote(&::langue::spaced(&words), &splices)
  }

  #[must_use]
  pub fn params(mut self, params: impl Into<ParamList>) -> Self {
    self.params = Some(::langue::Splice::splice(&Into::<ParamList>::into(params)));
    self
  }
}

impl ::langue::Splice for FuncBody {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! func_body {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    FuncBody::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `FuncBody`"))
  };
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

impl ::langue::AstNode for ParamList {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<ParamList> for ::langue::SyntaxElement {
  fn from(node: ParamList) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for ParamList {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! param_list {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    ParamList::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `ParamList`"))
  };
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

impl ::langue::AstNode for If {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<If> for ::langue::SyntaxElement {
  fn from(node: If) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for If {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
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
  pub fn new(
    condition: impl Into<Expr>,
    body: impl Into<Block>,
  ) -> Option<Self> {
    Self::quote(
      "elseif $condition then $body",
      &[
        ("condition", ::langue::Splice::splice(&Into::<Expr>::into(condition))),
        ("body", ::langue::Splice::splice(&Into::<Block>::into(body))),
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

impl ::langue::AstNode for ElseIf {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<ElseIf> for ::langue::SyntaxElement {
  fn from(node: ElseIf) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for ElseIf {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! else_if {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    ElseIf::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `ElseIf`"))
  };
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
  pub fn new(
    body: impl Into<Block>,
  ) -> Option<Self> {
    Self::quote(
      "else $body",
      &[
        ("body", ::langue::Splice::splice(&Into::<Block>::into(body))),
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

impl ::langue::AstNode for Else {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Else> for ::langue::SyntaxElement {
  fn from(node: Else) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Else {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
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
  pub fn new(
    condition: impl Into<Expr>,
    body: impl Into<Block>,
  ) -> Option<Self> {
    Self::quote(
      "while $condition do $body end",
      &[
        ("condition", ::langue::Splice::splice(&Into::<Expr>::into(condition))),
        ("body", ::langue::Splice::splice(&Into::<Block>::into(body))),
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

impl ::langue::AstNode for While {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<While> for ::langue::SyntaxElement {
  fn from(node: While) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for While {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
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
  pub fn new(
    body: impl Into<Block>,
    condition: impl Into<Expr>,
  ) -> Option<Self> {
    Self::quote(
      "repeat $body until $condition",
      &[
        ("body", ::langue::Splice::splice(&Into::<Block>::into(body))),
        ("condition", ::langue::Splice::splice(&Into::<Expr>::into(condition))),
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

impl ::langue::AstNode for Repeat {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Repeat> for ::langue::SyntaxElement {
  fn from(node: Repeat) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Repeat {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! repeat {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Repeat::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Repeat`"))
  };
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
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    let node = language().quote(template, splices, Self::cast)?;

    let text = ::langue::format_node(language(), node.syntax()).ok()?;

    language().quote(&text, &[], Self::cast)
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

impl From<For> for ::langue::SyntaxElement {
  fn from(node: For) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for For {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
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
  pub fn new(
    body: impl Into<Block>,
  ) -> Option<Self> {
    Self::quote(
      "do $body end",
      &[
        ("body", ::langue::Splice::splice(&Into::<Block>::into(body))),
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

impl ::langue::AstNode for Do {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Do> for ::langue::SyntaxElement {
  fn from(node: Do) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Do {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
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
  pub fn new(
  ) -> Option<Self> {
    Self::quote(
      "break",
      &[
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

impl ::langue::AstNode for Break {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Break> for ::langue::SyntaxElement {
  fn from(node: Break) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Break {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct ExprStat(::langue::SyntaxNode);

impl ExprStat {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(71);

  #[must_use]
  pub fn build(
    targets: impl Into<ExprList>,
  ) -> ExprStatBuilder {
    ExprStatBuilder {
      targets: ::langue::Splice::splice(&Into::<ExprList>::into(targets)),
      values: None,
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

impl From<ExprStat> for ::langue::SyntaxElement {
  fn from(node: ExprStat) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct ExprStatBuilder {
  targets: ::std::string::String,
  values: Option<::std::string::String>,
}

impl ExprStatBuilder {
  #[must_use]
  pub fn finish(self) -> Option<ExprStat> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    words.push("$targets".into());
    splices.push(("targets".into(), self.targets));
    if let Some(value) = self.values {
      words.push("=".into());
      words.push("$values".into());
      splices.push(("values".into(), value));
    }

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    ExprStat::quote(&::langue::spaced(&words), &splices)
  }

  #[must_use]
  pub fn values(mut self, values: impl Into<ExprList>) -> Self {
    self.values = Some(::langue::Splice::splice(&Into::<ExprList>::into(values)));
    self
  }
}

impl ::langue::Splice for ExprStat {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! expr_stat {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    ExprStat::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `ExprStat`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Return(::langue::SyntaxNode);

impl Return {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(72);

  #[must_use]
  pub fn build() -> ReturnBuilder {
    ReturnBuilder {
      values: None,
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

impl From<Return> for ::langue::SyntaxElement {
  fn from(node: Return) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct ReturnBuilder {
  values: Option<::std::string::String>,
}

impl ReturnBuilder {
  #[must_use]
  pub fn finish(self) -> Option<Return> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    words.push("return".into());
    if let Some(value) = self.values {
      words.push("$values".into());
      splices.push(("values".into(), value));
    }

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    Return::quote(&::langue::spaced(&words), &splices)
  }

  #[must_use]
  pub fn values(mut self, values: impl Into<ExprList>) -> Self {
    self.values = Some(::langue::Splice::splice(&Into::<ExprList>::into(values)));
    self
  }
}

impl ::langue::Splice for Return {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct NameList(::langue::SyntaxNode);

impl NameList {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(73);

  #[must_use]
  pub fn build() -> NameListBuilder {
    NameListBuilder {
      names: Vec::new(),
    }
  }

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

impl ::langue::AstNode for NameList {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<NameList> for ::langue::SyntaxElement {
  fn from(node: NameList) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct NameListBuilder {
  names: Vec<::std::string::String>,
}

impl NameListBuilder {
  #[must_use]
  pub fn finish(self) -> Option<NameList> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    for (index, value) in self.names.into_iter().enumerate() {
      if index > 0 {
        words.push(",".into());
      }

      let name = format!("names{index}");

      words.push(format!("${name}"));

      splices.push((name, value));
    }

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    NameList::quote(&::langue::spaced(&words), &splices)
  }

  #[must_use]
  pub fn names(mut self, names: impl IntoIterator<Item = impl ::langue::Splice>) -> Self {
    self
      .names
      .extend(names.into_iter().map(|value| ::langue::Splice::splice(&value)));
    self
  }
}

impl ::langue::Splice for NameList {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! name_list {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    NameList::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `NameList`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct ExprList(::langue::SyntaxNode);

impl ExprList {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(74);

  #[must_use]
  pub fn build() -> ExprListBuilder {
    ExprListBuilder {
      exprs: Vec::new(),
    }
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  pub fn exprs(&self) -> impl Iterator<Item = Expr> {
    self.0.children().filter_map(Expr::cast)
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

impl ::langue::AstNode for ExprList {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<ExprList> for ::langue::SyntaxElement {
  fn from(node: ExprList) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct ExprListBuilder {
  exprs: Vec<::std::string::String>,
}

impl ExprListBuilder {
  #[must_use]
  pub fn exprs(mut self, exprs: impl IntoIterator<Item = impl Into<Expr>>) -> Self {
    self
      .exprs
      .extend(exprs.into_iter().map(|value| ::langue::Splice::splice(&Into::<Expr>::into(value))));
    self
  }

  #[must_use]
  pub fn finish(self) -> Option<ExprList> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    for (index, value) in self.exprs.into_iter().enumerate() {
      if index > 0 {
        words.push(",".into());
      }

      let name = format!("exprs{index}");

      words.push(format!("${name}"));

      splices.push((name, value));
    }

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    ExprList::quote(&::langue::spaced(&words), &splices)
  }
}

impl ::langue::Splice for ExprList {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! expr_list {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    ExprList::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `ExprList`"))
  };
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

impl From<Call> for Expr {
  fn from(node: Call) -> Self {
    Self::Call(node)
  }
}

impl From<False> for Expr {
  fn from(node: False) -> Self {
    Self::False(node)
  }
}

impl From<Index> for Expr {
  fn from(node: Index) -> Self {
    Self::Index(node)
  }
}

impl From<Lambda> for Expr {
  fn from(node: Lambda) -> Self {
    Self::Lambda(node)
  }
}

impl From<Member> for Expr {
  fn from(node: Member) -> Self {
    Self::Member(node)
  }
}

impl From<Method> for Expr {
  fn from(node: Method) -> Self {
    Self::Method(node)
  }
}

impl From<Name> for Expr {
  fn from(node: Name) -> Self {
    Self::Name(node)
  }
}

impl From<Nil> for Expr {
  fn from(node: Nil) -> Self {
    Self::Nil(node)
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

impl From<String> for Expr {
  fn from(node: String) -> Self {
    Self::String(node)
  }
}

impl From<Table> for Expr {
  fn from(node: Table) -> Self {
    Self::Table(node)
  }
}

impl From<True> for Expr {
  fn from(node: True) -> Self {
    Self::True(node)
  }
}

impl From<Unary> for Expr {
  fn from(node: Unary) -> Self {
    Self::Unary(node)
  }
}

impl From<Vararg> for Expr {
  fn from(node: Vararg) -> Self {
    Self::Vararg(node)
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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(26..=39 | 42)))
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
pub struct Unary(::langue::SyntaxNode);

impl Unary {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(77);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn new(
    op: impl ::langue::Splice,
    operand: impl Into<Expr>,
  ) -> Option<Self> {
    Self::quote(
      "$op $operand",
      &[
        ("op", ::langue::Splice::splice(&op)),
        ("operand", ::langue::Splice::splice(&Into::<Expr>::into(operand))),
      ],
    )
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

impl ::langue::AstNode for Unary {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Unary> for ::langue::SyntaxElement {
  fn from(node: Unary) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Unary {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! unary {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Unary::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Unary`"))
  };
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
  pub fn build(
    callee: impl Into<Expr>,
  ) -> CallBuilder {
    CallBuilder {
      args: None,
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
  args: Option<::std::string::String>,
  callee: ::std::string::String,
}

impl CallBuilder {
  #[must_use]
  pub fn args(mut self, args: impl Into<ExprList>) -> Self {
    self.args = Some(::langue::Splice::splice(&Into::<ExprList>::into(args)));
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
    if let Some(value) = self.args {
      words.push("$args".into());
      splices.push(("args".into(), value));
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
pub struct Method(::langue::SyntaxNode);

impl Method {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(79);

  #[must_use]
  pub fn args(&self) -> Option<ExprList> {
    self.0.children().find_map(ExprList::cast)
  }

  #[must_use]
  pub fn build(
    receiver: impl Into<Expr>,
    method: impl ::langue::Splice,
  ) -> MethodBuilder {
    MethodBuilder {
      args: None,
      method: ::langue::Splice::splice(&method),
      receiver: ::langue::Splice::splice(&Into::<Expr>::into(receiver)),
    }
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
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    let node = language().quote(template, splices, Self::cast)?;

    let text = ::langue::format_node(language(), node.syntax()).ok()?;

    language().quote(&text, &[], Self::cast)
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

impl From<Method> for ::langue::SyntaxElement {
  fn from(node: Method) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct MethodBuilder {
  args: Option<::std::string::String>,
  method: ::std::string::String,
  receiver: ::std::string::String,
}

impl MethodBuilder {
  #[must_use]
  pub fn args(mut self, args: impl Into<ExprList>) -> Self {
    self.args = Some(::langue::Splice::splice(&Into::<ExprList>::into(args)));
    self
  }

  #[must_use]
  pub fn finish(self) -> Option<Method> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    words.push("$receiver".into());
    splices.push(("receiver".into(), self.receiver));
    words.push(":".into());
    words.push("$method".into());
    splices.push(("method".into(), self.method));
    words.push("(".into());
    if let Some(value) = self.args {
      words.push("$args".into());
      splices.push(("args".into(), value));
    }
    words.push(")".into());

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    Method::quote(&::langue::spaced(&words), &splices)
  }
}

impl ::langue::Splice for Method {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! method {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Method::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Method`"))
  };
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
  pub fn new(
    target: impl Into<Expr>,
    key: impl Into<Expr>,
  ) -> Option<Self> {
    Self::quote(
      "$target[$key]",
      &[
        ("target", ::langue::Splice::splice(&Into::<Expr>::into(target))),
        ("key", ::langue::Splice::splice(&Into::<Expr>::into(key))),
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

impl ::langue::AstNode for Index {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Index> for ::langue::SyntaxElement {
  fn from(node: Index) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Index {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! index {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Index::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Index`"))
  };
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
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(83);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(51)))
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
pub struct String(::langue::SyntaxNode);

impl String {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(84);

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

impl From<String> for ::langue::SyntaxElement {
  fn from(node: String) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for String {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! string {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    String::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `String`"))
  };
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
  pub fn new(
  ) -> Option<Self> {
    Self::quote(
      "nil",
      &[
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

impl ::langue::AstNode for Nil {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Nil> for ::langue::SyntaxElement {
  fn from(node: Nil) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Nil {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! nil {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Nil::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Nil`"))
  };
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
  pub fn new(
  ) -> Option<Self> {
    Self::quote(
      "true",
      &[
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

impl ::langue::AstNode for True {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<True> for ::langue::SyntaxElement {
  fn from(node: True) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for True {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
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
  pub fn new(
  ) -> Option<Self> {
    Self::quote(
      "false",
      &[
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

impl ::langue::AstNode for False {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<False> for ::langue::SyntaxElement {
  fn from(node: False) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for False {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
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
  pub fn new(
  ) -> Option<Self> {
    Self::quote(
      "...",
      &[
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

impl ::langue::AstNode for Vararg {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Vararg> for ::langue::SyntaxElement {
  fn from(node: Vararg) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Vararg {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! vararg {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Vararg::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Vararg`"))
  };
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
  pub fn new(
    body: impl Into<FuncBody>,
  ) -> Option<Self> {
    Self::quote(
      "function $body",
      &[
        ("body", ::langue::Splice::splice(&Into::<FuncBody>::into(body))),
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

impl ::langue::AstNode for Lambda {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Lambda> for ::langue::SyntaxElement {
  fn from(node: Lambda) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Lambda {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! lambda {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Lambda::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Lambda`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Table(::langue::SyntaxNode);

impl Table {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(90);

  #[must_use]
  pub fn build() -> TableBuilder {
    TableBuilder {
      fields: None,
    }
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn fields(&self) -> Option<FieldList> {
    self.0.children().find_map(FieldList::cast)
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

impl ::langue::AstNode for Table {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Table> for ::langue::SyntaxElement {
  fn from(node: Table) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct TableBuilder {
  fields: Option<::std::string::String>,
}

impl TableBuilder {
  #[must_use]
  pub fn fields(mut self, fields: impl Into<FieldList>) -> Self {
    self.fields = Some(::langue::Splice::splice(&Into::<FieldList>::into(fields)));
    self
  }

  #[must_use]
  pub fn finish(self) -> Option<Table> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    words.push("{".into());
    if let Some(value) = self.fields {
      words.push("$fields".into());
      splices.push(("fields".into(), value));
    }
    words.push("}".into());

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    Table::quote(&::langue::spaced(&words), &splices)
  }
}

impl ::langue::Splice for Table {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! table {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Table::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Table`"))
  };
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
  pub fn new(
    expr: impl Into<Expr>,
  ) -> Option<Self> {
    Self::quote(
      "($expr)",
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
pub struct FieldList(::langue::SyntaxNode);

impl FieldList {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(92);

  #[must_use]
  pub fn build() -> FieldListBuilder {
    FieldListBuilder {
      fields: Vec::new(),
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

impl ::langue::AstNode for FieldList {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<FieldList> for ::langue::SyntaxElement {
  fn from(node: FieldList) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct FieldListBuilder {
  fields: Vec<::std::string::String>,
}

impl FieldListBuilder {
  #[must_use]
  pub fn fields(mut self, fields: impl IntoIterator<Item = impl Into<Field>>) -> Self {
    self
      .fields
      .extend(fields.into_iter().map(|value| ::langue::Splice::splice(&Into::<Field>::into(value))));
    self
  }

  #[must_use]
  pub fn finish(self) -> Option<FieldList> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    for (index, value) in self.fields.into_iter().enumerate() {
      if index > 0 {
        words.push(",".into());
      }

      let name = format!("fields{index}");

      words.push(format!("${name}"));

      splices.push((name, value));
    }

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    FieldList::quote(&::langue::spaced(&words), &splices)
  }
}

impl ::langue::Splice for FieldList {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! field_list {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    FieldList::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `FieldList`"))
  };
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

impl From<Field> for ::langue::SyntaxElement {
  fn from(node: Field) -> Self {
    node.syntax().clone().into()
  }
}

impl From<Computed> for Field {
  fn from(node: Computed) -> Self {
    Self::Computed(node)
  }
}

impl From<Keyed> for Field {
  fn from(node: Keyed) -> Self {
    Self::Keyed(node)
  }
}

impl From<Positional> for Field {
  fn from(node: Positional) -> Self {
    Self::Positional(node)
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
  pub fn new(
    key: impl Into<Expr>,
    value: impl Into<Expr>,
  ) -> Option<Self> {
    Self::quote(
      "[$key] = $value",
      &[
        ("key", ::langue::Splice::splice(&Into::<Expr>::into(key))),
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

impl From<Computed> for ::langue::SyntaxElement {
  fn from(node: Computed) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Computed {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! computed {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Computed::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Computed`"))
  };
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
  pub fn new(
    key: impl ::langue::Splice,
    value: impl Into<Expr>,
  ) -> Option<Self> {
    Self::quote(
      "$key = $value",
      &[
        ("key", ::langue::Splice::splice(&key)),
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

impl ::langue::AstNode for Keyed {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Keyed> for ::langue::SyntaxElement {
  fn from(node: Keyed) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Keyed {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! keyed {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Keyed::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Keyed`"))
  };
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
  pub fn new(
    value: impl Into<Expr>,
  ) -> Option<Self> {
    Self::quote(
      "$value",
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

impl ::langue::AstNode for Positional {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Positional> for ::langue::SyntaxElement {
  fn from(node: Positional) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Positional {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! positional {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Positional::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Positional`"))
  };
}
