pub mod token {
  pub const NAME: ::langue::SyntaxKind = ::langue::SyntaxKind(36);
  pub const NUMBER: ::langue::SyntaxKind = ::langue::SyntaxKind(37);
  pub const STRING: ::langue::SyntaxKind = ::langue::SyntaxKind(38);
  pub const WHITESPACE: ::langue::SyntaxKind = ::langue::SyntaxKind(39);
  pub const COMMENT: ::langue::SyntaxKind = ::langue::SyntaxKind(40);
  pub const INDENT: ::langue::SyntaxKind = ::langue::SyntaxKind(41);
  pub const DEDENT: ::langue::SyntaxKind = ::langue::SyntaxKind(42);
  pub const NEWLINE: ::langue::SyntaxKind = ::langue::SyntaxKind(43);
}

#[must_use]
pub fn language() -> &'static ::langue::Language {
  static LANGUAGE: ::std::sync::OnceLock<::langue::Language> =
    ::std::sync::OnceLock::new();

  LANGUAGE.get_or_init(|| {
    "grammar python;\n\nkind function: hoisted @builtin(print | len | range | str);\nkind parameter: sequential;\nkind variable: sequential;\nkind binding: hoisted;\n\nindent 4;\n\nlayout indent: indent;\nlayout dedent: dedent;\nlayout newline: newline;\n\ntoken name = /[A-Za-z_][A-Za-z0-9_]*/;\ntoken number = /[0-9]+(\\.[0-9]+)?/ @highlight(number);\ntoken string = /\"([^\"\\\\\\n]|\\\\.)*\"|'([^'\\\\\\n]|\\\\.)*'/ @highlight(string);\ntrivia whitespace = /\\s+/;\ntrivia comment = /#[^\\n]*/;\n\nFile = Statement*;\n\nStatement @inline =\n  | Def\n  | If\n  | While\n  | For\n  | Return\n  | Pass\n  | Assign\n  | ExprStatement;\n\nDef @scope =\n  'def' name:name @def(function, outer) '(' parameters:Parameters? ')' ':'\n  body:Block;\nParameters = name @def(parameter) (',' name @def(parameter))* ','?;\nIf = 'if' condition:Expr ':' body:Block Elif* Else?;\nElif = 'elif' condition:Expr ':' body:Block;\nElse = 'else' ':' body:Block;\nWhile = 'while' condition:Expr ':' body:Block;\nFor = 'for' target:name @def(variable, scope: body) 'in' iterable:Expr ':' body:Block;\nReturn = 'return' value:Expr? newline;\nPass = 'pass' newline;\nAssign = target:name @def(variable, rebind) '=' value:Expr newline;\nExprStatement = Expr newline;\n\nBlock = newline indent Statement+ dedent;\n\nExpr =\n  | Binary: lhs:Expr op:'or' rhs:Expr @prec(1, left)\n  | Binary: lhs:Expr op:'and' rhs:Expr @prec(2, left)\n  | Not: 'not' operand:Expr @prec(3, prefix)\n  | Binary: lhs:Expr op:('==' | '!=' | '<' | '<=' | '>' | '>=') rhs:Expr @prec(4, left)\n  | Binary: lhs:Expr op:('+' | '-') rhs:Expr @prec(5, left)\n  | Binary: lhs:Expr op:('*' | '/' | '%') rhs:Expr @prec(6, left)\n  | Negate: '-' operand:Expr @prec(7, prefix)\n  | Call: callee:Expr '(' arguments:Arguments? ')' @prec(8, postfix)\n  | Index: target:Expr '[' index:Expr ']' @prec(8, postfix)\n  | Name: name @ref(variable | parameter | function | binding)\n  | Number: number\n  | String: string\n  | Constant: ('True' | 'False' | 'None')\n  | List: '[' items:Items? ']'\n  | Paren: '(' inner:Expr ')';\n\nItems @scope = Expr (Comprehension | (',' Expr)* ','?);\nComprehension = 'for' target:name @def(binding) 'in' iterable:Expr;\n\nArguments = Expr (',' Expr)* ','?;\n"
      .parse::<::langue::Language>()
      .expect("grammar is valid")
  })
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct File(::langue::SyntaxNode);

impl File {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(44);

  #[must_use]
  pub fn build() -> FileBuilder {
    FileBuilder {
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

impl ::langue::AstNode for File {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<File> for ::langue::SyntaxElement {
  fn from(node: File) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct FileBuilder {
  statements: Vec<::std::string::String>,
}

impl FileBuilder {
  #[must_use]
  pub fn finish(self) -> Option<File> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    for (index, value) in self.statements.into_iter().enumerate() {
      let name = format!("statements{index}");

      words.push(format!("${name}"));

      splices.push((name, value));
    }

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    File::quote(&::langue::spaced(&words), &splices)
  }

  #[must_use]
  pub fn statements(mut self, statements: impl IntoIterator<Item = impl Into<Statement>>) -> Self {
    self
      .statements
      .extend(statements.into_iter().map(|value| ::langue::Splice::splice(&Into::<Statement>::into(value))));
    self
  }
}

impl ::langue::Splice for File {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Statement {
  Assign(Assign),
  Def(Def),
  ExprStatement(ExprStatement),
  For(For),
  If(If),
  Pass(Pass),
  Return(Return),
  While(While),
}

impl Statement {
  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    match node.kind() {
      Assign::KIND => Assign::cast(node).map(Self::Assign),
      Def::KIND => Def::cast(node).map(Self::Def),
      ExprStatement::KIND => ExprStatement::cast(node).map(Self::ExprStatement),
      For::KIND => For::cast(node).map(Self::For),
      If::KIND => If::cast(node).map(Self::If),
      Pass::KIND => Pass::cast(node).map(Self::Pass),
      Return::KIND => Return::cast(node).map(Self::Return),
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
      Self::Assign(node) => node.syntax(),
      Self::Def(node) => node.syntax(),
      Self::ExprStatement(node) => node.syntax(),
      Self::For(node) => node.syntax(),
      Self::If(node) => node.syntax(),
      Self::Pass(node) => node.syntax(),
      Self::Return(node) => node.syntax(),
      Self::While(node) => node.syntax(),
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

impl From<Assign> for Statement {
  fn from(node: Assign) -> Self {
    Self::Assign(node)
  }
}

impl From<Def> for Statement {
  fn from(node: Def) -> Self {
    Self::Def(node)
  }
}

impl From<ExprStatement> for Statement {
  fn from(node: ExprStatement) -> Self {
    Self::ExprStatement(node)
  }
}

impl From<For> for Statement {
  fn from(node: For) -> Self {
    Self::For(node)
  }
}

impl From<If> for Statement {
  fn from(node: If) -> Self {
    Self::If(node)
  }
}

impl From<Pass> for Statement {
  fn from(node: Pass) -> Self {
    Self::Pass(node)
  }
}

impl From<Return> for Statement {
  fn from(node: Return) -> Self {
    Self::Return(node)
  }
}

impl From<While> for Statement {
  fn from(node: While) -> Self {
    Self::While(node)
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
pub struct Def(::langue::SyntaxNode);

impl Def {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(46);

  #[must_use]
  pub fn body(&self) -> Option<Block> {
    self.0.children().find_map(Block::cast)
  }

  #[must_use]
  pub fn build(
    name: impl ::langue::Splice,
    body: impl Into<Block>,
  ) -> DefBuilder {
    DefBuilder {
      body: ::langue::Splice::splice(&Into::<Block>::into(body)),
      name: ::langue::Splice::splice(&name),
      parameters: None,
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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(36)))
  }

  #[must_use]
  pub fn parameters(&self) -> Option<Parameters> {
    self.0.children().find_map(Parameters::cast)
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

impl ::langue::AstNode for Def {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Def> for ::langue::SyntaxElement {
  fn from(node: Def) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct DefBuilder {
  body: ::std::string::String,
  name: ::std::string::String,
  parameters: Option<::std::string::String>,
}

impl DefBuilder {
  #[must_use]
  pub fn finish(self) -> Option<Def> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    words.push("def".into());
    words.push("$name".into());
    splices.push(("name".into(), self.name));
    words.push("(".into());
    if let Some(value) = self.parameters {
      words.push("$parameters".into());
      splices.push(("parameters".into(), value));
    }
    words.push(")".into());
    words.push(":".into());
    words.push("$body".into());
    splices.push(("body".into(), self.body));

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    Def::quote(&::langue::spaced(&words), &splices)
  }

  #[must_use]
  pub fn parameters(mut self, parameters: impl Into<Parameters>) -> Self {
    self.parameters = Some(::langue::Splice::splice(&Into::<Parameters>::into(parameters)));
    self
  }
}

impl ::langue::Splice for Def {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! def {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Def::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Def`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Parameters(::langue::SyntaxNode);

impl Parameters {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(47);

  #[must_use]
  pub fn build() -> ParametersBuilder {
    ParametersBuilder {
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
      .filter(|token| matches!(token.kind(), ::langue::SyntaxKind(36)))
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

impl ::langue::AstNode for Parameters {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Parameters> for ::langue::SyntaxElement {
  fn from(node: Parameters) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct ParametersBuilder {
  names: Vec<::std::string::String>,
}

impl ParametersBuilder {
  #[must_use]
  pub fn finish(self) -> Option<Parameters> {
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

    Parameters::quote(&::langue::spaced(&words), &splices)
  }

  #[must_use]
  pub fn names(mut self, names: impl IntoIterator<Item = impl ::langue::Splice>) -> Self {
    self
      .names
      .extend(names.into_iter().map(|value| ::langue::Splice::splice(&value)));
    self
  }
}

impl ::langue::Splice for Parameters {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! parameters {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Parameters::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Parameters`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct If(::langue::SyntaxNode);

impl If {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(48);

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

  pub fn elifs(&self) -> impl Iterator<Item = Elif> {
    self.0.children().filter_map(Elif::cast)
  }

  #[must_use]
  pub fn r#else(&self) -> Option<Else> {
    self.0.children().find_map(Else::cast)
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
pub struct Elif(::langue::SyntaxNode);

impl Elif {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(49);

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
      "elif $condition: $body",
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

impl ::langue::AstNode for Elif {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Elif> for ::langue::SyntaxElement {
  fn from(node: Elif) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Elif {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! elif {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Elif::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Elif`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Else(::langue::SyntaxNode);

impl Else {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(50);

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
      "else: $body",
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
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(51);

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
      "while $condition: $body",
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
pub struct For(::langue::SyntaxNode);

impl For {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(52);

  #[must_use]
  pub fn body(&self) -> Option<Block> {
    self.0.children().find_map(Block::cast)
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn iterable(&self) -> Option<Expr> {
    self.0.children().find_map(Expr::cast)
  }

  #[must_use]
  pub fn new(
    target: impl ::langue::Splice,
    iterable: impl Into<Expr>,
    body: impl Into<Block>,
  ) -> Option<Self> {
    Self::quote(
      "for $target in $iterable: $body",
      &[
        ("target", ::langue::Splice::splice(&target)),
        ("iterable", ::langue::Splice::splice(&Into::<Expr>::into(iterable))),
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

  #[must_use]
  pub fn target(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(36)))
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
pub struct Return(::langue::SyntaxNode);

impl Return {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(53);

  #[must_use]
  pub fn build(
    newline: impl ::langue::Splice,
  ) -> ReturnBuilder {
    ReturnBuilder {
      newline: ::langue::Splice::splice(&newline),
      value: None,
    }
  }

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(43)))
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

#[derive(Clone, Debug)]
pub struct ReturnBuilder {
  newline: ::std::string::String,
  value: Option<::std::string::String>,
}

impl ReturnBuilder {
  #[must_use]
  pub fn finish(self) -> Option<Return> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    words.push("return".into());
    if let Some(value) = self.value {
      words.push("$value".into());
      splices.push(("value".into(), value));
    }
    words.push("$newline".into());
    splices.push(("newline".into(), self.newline));

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    Return::quote(&::langue::spaced(&words), &splices)
  }

  #[must_use]
  pub fn value(mut self, value: impl Into<Expr>) -> Self {
    self.value = Some(::langue::Splice::splice(&Into::<Expr>::into(value)));
    self
  }
}

impl ::langue::Splice for Return {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Pass(::langue::SyntaxNode);

impl Pass {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(54);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn new(
    newline: impl ::langue::Splice,
  ) -> Option<Self> {
    Self::quote(
      "pass $newline",
      &[
        ("newline", ::langue::Splice::splice(&newline)),
      ],
    )
  }

  #[must_use]
  pub fn newline(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(43)))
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

impl ::langue::AstNode for Pass {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Pass> for ::langue::SyntaxElement {
  fn from(node: Pass) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Pass {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! pass {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Pass::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Pass`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Assign(::langue::SyntaxNode);

impl Assign {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(55);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn new(
    target: impl ::langue::Splice,
    value: impl Into<Expr>,
    newline: impl ::langue::Splice,
  ) -> Option<Self> {
    Self::quote(
      "$target = $value $newline",
      &[
        ("target", ::langue::Splice::splice(&target)),
        ("value", ::langue::Splice::splice(&Into::<Expr>::into(value))),
        ("newline", ::langue::Splice::splice(&newline)),
      ],
    )
  }

  #[must_use]
  pub fn newline(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(43)))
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
  pub fn target(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(36)))
  }

  #[must_use]
  pub fn value(&self) -> Option<Expr> {
    self.0.children().find_map(Expr::cast)
  }
}

impl ::langue::AstNode for Assign {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Assign> for ::langue::SyntaxElement {
  fn from(node: Assign) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Assign {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! assign {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Assign::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Assign`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct ExprStatement(::langue::SyntaxNode);

impl ExprStatement {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(56);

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
    newline: impl ::langue::Splice,
  ) -> Option<Self> {
    Self::quote(
      "$expr $newline",
      &[
        ("expr", ::langue::Splice::splice(&Into::<Expr>::into(expr))),
        ("newline", ::langue::Splice::splice(&newline)),
      ],
    )
  }

  #[must_use]
  pub fn newline(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(43)))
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
pub struct Block(::langue::SyntaxNode);

impl Block {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(57);

  #[must_use]
  pub fn build(
    newline: impl ::langue::Splice,
    indent: impl ::langue::Splice,
    dedent: impl ::langue::Splice,
  ) -> BlockBuilder {
    BlockBuilder {
      dedent: ::langue::Splice::splice(&dedent),
      indent: ::langue::Splice::splice(&indent),
      newline: ::langue::Splice::splice(&newline),
      statements: Vec::new(),
    }
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn dedent(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(42)))
  }

  #[must_use]
  pub fn indent(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(41)))
  }

  #[must_use]
  pub fn newline(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(43)))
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
  dedent: ::std::string::String,
  indent: ::std::string::String,
  newline: ::std::string::String,
  statements: Vec<::std::string::String>,
}

impl BlockBuilder {
  #[must_use]
  pub fn finish(self) -> Option<Block> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    words.push("$newline".into());
    splices.push(("newline".into(), self.newline));
    words.push("$indent".into());
    splices.push(("indent".into(), self.indent));
    for (index, value) in self.statements.into_iter().enumerate() {
      let name = format!("statements{index}");

      words.push(format!("${name}"));

      splices.push((name, value));
    }
    words.push("$dedent".into());
    splices.push(("dedent".into(), self.dedent));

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
pub enum Expr {
  Binary(Binary),
  Call(Call),
  Constant(Constant),
  Index(Index),
  List(List),
  Name(Name),
  Negate(Negate),
  Not(Not),
  Number(Number),
  Paren(Paren),
  String(String),
}

impl Expr {
  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    match node.kind() {
      Binary::KIND => Binary::cast(node).map(Self::Binary),
      Call::KIND => Call::cast(node).map(Self::Call),
      Constant::KIND => Constant::cast(node).map(Self::Constant),
      Index::KIND => Index::cast(node).map(Self::Index),
      List::KIND => List::cast(node).map(Self::List),
      Name::KIND => Name::cast(node).map(Self::Name),
      Negate::KIND => Negate::cast(node).map(Self::Negate),
      Not::KIND => Not::cast(node).map(Self::Not),
      Number::KIND => Number::cast(node).map(Self::Number),
      Paren::KIND => Paren::cast(node).map(Self::Paren),
      String::KIND => String::cast(node).map(Self::String),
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
      Self::Constant(node) => node.syntax(),
      Self::Index(node) => node.syntax(),
      Self::List(node) => node.syntax(),
      Self::Name(node) => node.syntax(),
      Self::Negate(node) => node.syntax(),
      Self::Not(node) => node.syntax(),
      Self::Number(node) => node.syntax(),
      Self::Paren(node) => node.syntax(),
      Self::String(node) => node.syntax(),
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

impl From<Constant> for Expr {
  fn from(node: Constant) -> Self {
    Self::Constant(node)
  }
}

impl From<Index> for Expr {
  fn from(node: Index) -> Self {
    Self::Index(node)
  }
}

impl From<List> for Expr {
  fn from(node: List) -> Self {
    Self::List(node)
  }
}

impl From<Name> for Expr {
  fn from(node: Name) -> Self {
    Self::Name(node)
  }
}

impl From<Negate> for Expr {
  fn from(node: Negate) -> Self {
    Self::Negate(node)
  }
}

impl From<Not> for Expr {
  fn from(node: Not) -> Self {
    Self::Not(node)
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
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(59);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(17..=18 | 20..=30)))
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
pub struct Not(::langue::SyntaxNode);

impl Not {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(60);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn new(
    operand: impl Into<Expr>,
  ) -> Option<Self> {
    Self::quote(
      "not $operand",
      &[
        ("operand", ::langue::Splice::splice(&Into::<Expr>::into(operand))),
      ],
    )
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

impl ::langue::AstNode for Not {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Not> for ::langue::SyntaxElement {
  fn from(node: Not) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Not {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! not {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Not::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Not`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Negate(::langue::SyntaxNode);

impl Negate {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(61);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn new(
    operand: impl Into<Expr>,
  ) -> Option<Self> {
    Self::quote(
      "- $operand",
      &[
        ("operand", ::langue::Splice::splice(&Into::<Expr>::into(operand))),
      ],
    )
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

impl ::langue::AstNode for Negate {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Negate> for ::langue::SyntaxElement {
  fn from(node: Negate) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Negate {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! negate {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Negate::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Negate`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Call(::langue::SyntaxNode);

impl Call {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(62);

  #[must_use]
  pub fn arguments(&self) -> Option<Arguments> {
    self.0.children().find_map(Arguments::cast)
  }

  #[must_use]
  pub fn build(
    callee: impl Into<Expr>,
  ) -> CallBuilder {
    CallBuilder {
      arguments: None,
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
  arguments: Option<::std::string::String>,
  callee: ::std::string::String,
}

impl CallBuilder {
  #[must_use]
  pub fn arguments(mut self, arguments: impl Into<Arguments>) -> Self {
    self.arguments = Some(::langue::Splice::splice(&Into::<Arguments>::into(arguments)));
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
    if let Some(value) = self.arguments {
      words.push("$arguments".into());
      splices.push(("arguments".into(), value));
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
pub struct Index(::langue::SyntaxNode);

impl Index {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(63);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn index(&self) -> Option<Expr> {
    self.0.children().filter_map(Expr::cast).nth(1)
  }

  #[must_use]
  pub fn new(
    target: impl Into<Expr>,
    index: impl Into<Expr>,
  ) -> Option<Self> {
    Self::quote(
      "$target[$index]",
      &[
        ("target", ::langue::Splice::splice(&Into::<Expr>::into(target))),
        ("index", ::langue::Splice::splice(&Into::<Expr>::into(index))),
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
pub struct Name(::langue::SyntaxNode);

impl Name {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(64);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(36)))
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
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(65);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(37)))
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
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(66);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(38)))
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
pub struct Constant(::langue::SyntaxNode);

impl Constant {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(67);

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

impl ::langue::AstNode for Constant {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Constant> for ::langue::SyntaxElement {
  fn from(node: Constant) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Constant {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! constant {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Constant::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Constant`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct List(::langue::SyntaxNode);

impl List {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(68);

  #[must_use]
  pub fn build() -> ListBuilder {
    ListBuilder {
      items: None,
    }
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn items(&self) -> Option<Items> {
    self.0.children().find_map(Items::cast)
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

impl ::langue::AstNode for List {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<List> for ::langue::SyntaxElement {
  fn from(node: List) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct ListBuilder {
  items: Option<::std::string::String>,
}

impl ListBuilder {
  #[must_use]
  pub fn finish(self) -> Option<List> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    words.push("[".into());
    if let Some(value) = self.items {
      words.push("$items".into());
      splices.push(("items".into(), value));
    }
    words.push("]".into());

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    List::quote(&::langue::spaced(&words), &splices)
  }

  #[must_use]
  pub fn items(mut self, items: impl Into<Items>) -> Self {
    self.items = Some(::langue::Splice::splice(&Into::<Items>::into(items)));
    self
  }
}

impl ::langue::Splice for List {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! list {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    List::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `List`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Paren(::langue::SyntaxNode);

impl Paren {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(69);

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
pub struct Items(::langue::SyntaxNode);

impl Items {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(70);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn comprehension(&self) -> Option<Comprehension> {
    self.0.children().find_map(Comprehension::cast)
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

impl ::langue::AstNode for Items {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Items> for ::langue::SyntaxElement {
  fn from(node: Items) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Items {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! items {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Items::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Items`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Comprehension(::langue::SyntaxNode);

impl Comprehension {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(71);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn iterable(&self) -> Option<Expr> {
    self.0.children().find_map(Expr::cast)
  }

  #[must_use]
  pub fn new(
    target: impl ::langue::Splice,
    iterable: impl Into<Expr>,
  ) -> Option<Self> {
    Self::quote(
      "for $target in $iterable",
      &[
        ("target", ::langue::Splice::splice(&target)),
        ("iterable", ::langue::Splice::splice(&Into::<Expr>::into(iterable))),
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
  pub fn target(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(36)))
  }
}

impl ::langue::AstNode for Comprehension {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Comprehension> for ::langue::SyntaxElement {
  fn from(node: Comprehension) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Comprehension {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! comprehension {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Comprehension::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Comprehension`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Arguments(::langue::SyntaxNode);

impl Arguments {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(72);

  #[must_use]
  pub fn build() -> ArgumentsBuilder {
    ArgumentsBuilder {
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

impl ::langue::AstNode for Arguments {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Arguments> for ::langue::SyntaxElement {
  fn from(node: Arguments) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct ArgumentsBuilder {
  exprs: Vec<::std::string::String>,
}

impl ArgumentsBuilder {
  #[must_use]
  pub fn exprs(mut self, exprs: impl IntoIterator<Item = impl Into<Expr>>) -> Self {
    self
      .exprs
      .extend(exprs.into_iter().map(|value| ::langue::Splice::splice(&Into::<Expr>::into(value))));
    self
  }

  #[must_use]
  pub fn finish(self) -> Option<Arguments> {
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

    Arguments::quote(&::langue::spaced(&words), &splices)
  }
}

impl ::langue::Splice for Arguments {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! arguments {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Arguments::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Arguments`"))
  };
}
