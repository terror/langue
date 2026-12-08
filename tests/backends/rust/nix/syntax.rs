pub mod token {
  pub const PATH: ::langue::SyntaxKind = ::langue::SyntaxKind(40);
  pub const SEARCH: ::langue::SyntaxKind = ::langue::SyntaxKind(41);
  pub const NUMBER: ::langue::SyntaxKind = ::langue::SyntaxKind(42);
  pub const NAME: ::langue::SyntaxKind = ::langue::SyntaxKind(43);
  pub const LBRACE: ::langue::SyntaxKind = ::langue::SyntaxKind(44);
  pub const RBRACE: ::langue::SyntaxKind = ::langue::SyntaxKind(45);
  pub const QUOTE: ::langue::SyntaxKind = ::langue::SyntaxKind(46);
  pub const UNQUOTE: ::langue::SyntaxKind = ::langue::SyntaxKind(47);
  pub const TEXT: ::langue::SyntaxKind = ::langue::SyntaxKind(48);
  pub const OPEN: ::langue::SyntaxKind = ::langue::SyntaxKind(49);
  pub const CLOSE: ::langue::SyntaxKind = ::langue::SyntaxKind(50);
  pub const LINES: ::langue::SyntaxKind = ::langue::SyntaxKind(51);
  pub const INTERPOLATE: ::langue::SyntaxKind = ::langue::SyntaxKind(52);
  pub const WHITESPACE: ::langue::SyntaxKind = ::langue::SyntaxKind(53);
  pub const COMMENT: ::langue::SyntaxKind = ::langue::SyntaxKind(54);
}

#[must_use]
pub fn language() -> &'static ::langue::Language {
  static LANGUAGE: ::std::sync::OnceLock<::langue::Language> =
    ::std::sync::OnceLock::new();

  LANGUAGE.get_or_init(|| {
    "grammar nix;\n\nmode string;\nmode indented;\n\nkind attribute: hoisted @export;\nkind variable: hoisted @export @builtin(\n  abort | builtins | derivation | false | map | null | throw | toString | true\n);\n\ntoken path = /\\.{1,2}(\\/[A-Za-z0-9._+-]+)+/ @highlight(string);\ntoken search = /<[A-Za-z0-9._+-]+(\\/[A-Za-z0-9._+-]+)*>/ @highlight(string);\ntoken number = /[0-9]+(\\.[0-9]+)?/ @highlight(number);\ntoken name = /[A-Za-z_][A-Za-z0-9_'-]*/;\ntoken lbrace = /\\{/ @push(default);\ntoken rbrace = /\\}/ @pop;\ntoken quote = /\"/ @push(string) @highlight(string);\ntoken unquote = /\"/ @mode(string) @pop @highlight(string);\ntoken text = /([^\"\\\\$]|\\\\[\\s\\S]|\\$\\$)+|\\$/ @mode(string) @highlight(string);\ntoken open = /''/ @push(indented) @highlight(string);\ntoken close = /''/ @mode(indented) @pop @highlight(string);\ntoken lines = /([^'$]|'[^'$]|'''|''\\$|''\\\\[\\s\\S]|\\$\\$)+|'|\\$/ @mode(indented) @highlight(string);\ntoken interpolate = /\\$\\{/ @mode(string | indented) @push(default);\ntrivia whitespace = /\\s+/;\ntrivia comment = /#[^\\n]*|\\/\\*([^*]|\\*+[^*\\/])*\\*+\\// @highlight(comment);\n\nFile = body:Expr;\n\nExpr =\n  | Function: Lambda\n  | Let: LetIn\n  | With: 'with' scope:Expr ';' body:Expr\n  | If: 'if' condition:Expr 'then' then:Expr 'else' else:Expr\n  | Binary: lhs:Expr op:'->' rhs:Expr @prec(1, right)\n  | Binary: lhs:Expr op:'||' rhs:Expr @prec(2, left)\n  | Binary: lhs:Expr op:'&&' rhs:Expr @prec(3, left)\n  | Binary: lhs:Expr op:('==' | '!=') rhs:Expr @prec(4, left)\n  | Binary: lhs:Expr op:('<' | '<=' | '>' | '>=') rhs:Expr @prec(5, left)\n  | Binary: lhs:Expr op:'//' rhs:Expr @prec(6, right)\n  | Not: '!' operand:Expr @prec(7, prefix)\n  | Binary: lhs:Expr op:('+' | '-') rhs:Expr @prec(8, left)\n  | Binary: lhs:Expr op:('*' | '/') rhs:Expr @prec(9, left)\n  | Binary: lhs:Expr op:'++' rhs:Expr @prec(10, right)\n  | Has: target:Expr '?' attribute:name @prec(11, postfix)\n  | Negate: '-' operand:Expr @prec(12, prefix)\n  | Apply: function:Expr argument:Operand @prec(13, postfix)\n  | Select: target:Expr '.' attribute:name @ref(attribute | variable, member) @prec(14, postfix)\n  | Import: 'import' (path @import | search)\n  | Search: search\n  | Name: name @ref(variable)\n  | Number: number\n  | Path: path\n  | String: quote parts:Part* unquote\n  | Indented: open parts:Line* close\n  | List: '[' items:Operand* ']'\n  | Set: lbrace attributes:Attribute* rbrace\n  | Rec: 'rec' lbrace bindings:Binding* rbrace\n  | Paren: '(' inner:Expr ')';\n\nOperand =\n  | Select: target:Operand '.' attribute:name @ref(attribute | variable, member) @prec(1, postfix)\n  | Name: name @ref(variable)\n  | Number: number\n  | Path: path\n  | Search: search\n  | String: quote parts:Part* unquote\n  | Indented: open parts:Line* close\n  | List: '[' items:Operand* ']'\n  | Set: lbrace attributes:Attribute* rbrace\n  | Rec: 'rec' lbrace bindings:Binding* rbrace\n  | Paren: '(' inner:Expr ')';\n\nLambda @scope = parameter:Parameter ':' body:Expr;\nParameter =\n  | Simple: name @def(variable)\n  | Pattern: name @def(variable) '@' lbrace (Formal (',' Formal)* (',' '...')?)? rbrace;\nFormal = name @def(variable) ('?' default:Expr)?;\n\nLetIn @scope = 'let' bindings:Bindings 'in' body:Expr;\nBindings = Binding*;\n\nBinding @scope =\n  | Assign: name:name @def(variable, members) '=' value:Expr ';'\n  | Inherit: 'inherit' (name @ref(variable))* ';';\nAttribute @scope =\n  | Field: name:name @def(attribute, members) '=' value:Expr ';'\n  | Inherit: 'inherit' (name @ref(variable))* ';';\n\nPart = Text: text | Interpolation: interpolate Expr rbrace;\nLine = Text: lines | Interpolation: interpolate Expr rbrace;\n"
      .parse::<::langue::Language>()
      .expect("grammar is valid")
  })
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct File(::langue::SyntaxNode);

impl File {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(55);

  #[must_use]
  pub fn body(&self) -> Option<Expr> {
    self.0.children().find_map(Expr::cast)
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn new(
    body: impl Into<Expr>,
  ) -> Option<Self> {
    Self::quote(
      "$body",
      &[
        ("body", ::langue::Splice::splice(&Into::<Expr>::into(body))),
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

impl ::langue::Splice for File {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Expr {
  Apply(Apply),
  Binary(Binary),
  Function(Function),
  Has(Has),
  If(If),
  Import(Import),
  Indented(Indented),
  Let(Let),
  List(List),
  Name(Name),
  Negate(Negate),
  Not(Not),
  Number(Number),
  Paren(Paren),
  Path(Path),
  Rec(Rec),
  Search(Search),
  Select(Select),
  Set(Set),
  String(String),
  With(With),
}

impl Expr {
  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    match node.kind() {
      Apply::KIND => Apply::cast(node).map(Self::Apply),
      Binary::KIND => Binary::cast(node).map(Self::Binary),
      Function::KIND => Function::cast(node).map(Self::Function),
      Has::KIND => Has::cast(node).map(Self::Has),
      If::KIND => If::cast(node).map(Self::If),
      Import::KIND => Import::cast(node).map(Self::Import),
      Indented::KIND => Indented::cast(node).map(Self::Indented),
      Let::KIND => Let::cast(node).map(Self::Let),
      List::KIND => List::cast(node).map(Self::List),
      Name::KIND => Name::cast(node).map(Self::Name),
      Negate::KIND => Negate::cast(node).map(Self::Negate),
      Not::KIND => Not::cast(node).map(Self::Not),
      Number::KIND => Number::cast(node).map(Self::Number),
      Paren::KIND => Paren::cast(node).map(Self::Paren),
      Path::KIND => Path::cast(node).map(Self::Path),
      Rec::KIND => Rec::cast(node).map(Self::Rec),
      Search::KIND => Search::cast(node).map(Self::Search),
      Select::KIND => Select::cast(node).map(Self::Select),
      Set::KIND => Set::cast(node).map(Self::Set),
      String::KIND => String::cast(node).map(Self::String),
      With::KIND => With::cast(node).map(Self::With),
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
      Self::Apply(node) => node.syntax(),
      Self::Binary(node) => node.syntax(),
      Self::Function(node) => node.syntax(),
      Self::Has(node) => node.syntax(),
      Self::If(node) => node.syntax(),
      Self::Import(node) => node.syntax(),
      Self::Indented(node) => node.syntax(),
      Self::Let(node) => node.syntax(),
      Self::List(node) => node.syntax(),
      Self::Name(node) => node.syntax(),
      Self::Negate(node) => node.syntax(),
      Self::Not(node) => node.syntax(),
      Self::Number(node) => node.syntax(),
      Self::Paren(node) => node.syntax(),
      Self::Path(node) => node.syntax(),
      Self::Rec(node) => node.syntax(),
      Self::Search(node) => node.syntax(),
      Self::Select(node) => node.syntax(),
      Self::Set(node) => node.syntax(),
      Self::String(node) => node.syntax(),
      Self::With(node) => node.syntax(),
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

impl From<Apply> for Expr {
  fn from(node: Apply) -> Self {
    Self::Apply(node)
  }
}

impl From<Binary> for Expr {
  fn from(node: Binary) -> Self {
    Self::Binary(node)
  }
}

impl From<Function> for Expr {
  fn from(node: Function) -> Self {
    Self::Function(node)
  }
}

impl From<Has> for Expr {
  fn from(node: Has) -> Self {
    Self::Has(node)
  }
}

impl From<If> for Expr {
  fn from(node: If) -> Self {
    Self::If(node)
  }
}

impl From<Import> for Expr {
  fn from(node: Import) -> Self {
    Self::Import(node)
  }
}

impl From<Indented> for Expr {
  fn from(node: Indented) -> Self {
    Self::Indented(node)
  }
}

impl From<Let> for Expr {
  fn from(node: Let) -> Self {
    Self::Let(node)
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

impl From<Path> for Expr {
  fn from(node: Path) -> Self {
    Self::Path(node)
  }
}

impl From<Rec> for Expr {
  fn from(node: Rec) -> Self {
    Self::Rec(node)
  }
}

impl From<Search> for Expr {
  fn from(node: Search) -> Self {
    Self::Search(node)
  }
}

impl From<Select> for Expr {
  fn from(node: Select) -> Self {
    Self::Select(node)
  }
}

impl From<Set> for Expr {
  fn from(node: Set) -> Self {
    Self::Set(node)
  }
}

impl From<String> for Expr {
  fn from(node: String) -> Self {
    Self::String(node)
  }
}

impl From<With> for Expr {
  fn from(node: With) -> Self {
    Self::With(node)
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
pub struct Function(::langue::SyntaxNode);

impl Function {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(57);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn lambda(&self) -> Option<Lambda> {
    self.0.children().find_map(Lambda::cast)
  }

  #[must_use]
  pub fn new(
    lambda: impl Into<Lambda>,
  ) -> Option<Self> {
    Self::quote(
      "$lambda",
      &[
        ("lambda", ::langue::Splice::splice(&Into::<Lambda>::into(lambda))),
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
pub struct Let(::langue::SyntaxNode);

impl Let {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(58);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn let_in(&self) -> Option<LetIn> {
    self.0.children().find_map(LetIn::cast)
  }

  #[must_use]
  pub fn new(
    let_in: impl Into<LetIn>,
  ) -> Option<Self> {
    Self::quote(
      "$let_in",
      &[
        ("let_in", ::langue::Splice::splice(&Into::<LetIn>::into(let_in))),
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
pub struct With(::langue::SyntaxNode);

impl With {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(59);

  #[must_use]
  pub fn body(&self) -> Option<Expr> {
    self.0.children().filter_map(Expr::cast).nth(1)
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn new(
    scope: impl Into<Expr>,
    body: impl Into<Expr>,
  ) -> Option<Self> {
    Self::quote(
      "with $scope; $body",
      &[
        ("scope", ::langue::Splice::splice(&Into::<Expr>::into(scope))),
        ("body", ::langue::Splice::splice(&Into::<Expr>::into(body))),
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
  pub fn scope(&self) -> Option<Expr> {
    self.0.children().find_map(Expr::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for With {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<With> for ::langue::SyntaxElement {
  fn from(node: With) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for With {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! with {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    With::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `With`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct If(::langue::SyntaxNode);

impl If {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(60);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn condition(&self) -> Option<Expr> {
    self.0.children().find_map(Expr::cast)
  }

  #[must_use]
  pub fn r#else(&self) -> Option<Expr> {
    self.0.children().filter_map(Expr::cast).nth(2)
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
  pub fn then(&self) -> Option<Expr> {
    self.0.children().filter_map(Expr::cast).nth(1)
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
pub struct Binary(::langue::SyntaxNode);

impl Binary {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(61);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(8..=17 | 19..=23)))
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
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(62);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn new(
    operand: impl Into<Expr>,
  ) -> Option<Self> {
    Self::quote(
      "! $operand",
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
pub struct Has(::langue::SyntaxNode);

impl Has {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(63);

  #[must_use]
  pub fn attribute(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(43)))
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn new(
    target: impl Into<Expr>,
    attribute: impl ::langue::Splice,
  ) -> Option<Self> {
    Self::quote(
      "$target ? $attribute",
      &[
        ("target", ::langue::Splice::splice(&Into::<Expr>::into(target))),
        ("attribute", ::langue::Splice::splice(&attribute)),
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

impl ::langue::AstNode for Has {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Has> for ::langue::SyntaxElement {
  fn from(node: Has) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Has {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! has {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Has::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Has`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Negate(::langue::SyntaxNode);

impl Negate {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(64);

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
pub struct Apply(::langue::SyntaxNode);

impl Apply {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(65);

  #[must_use]
  pub fn argument(&self) -> Option<Operand> {
    self.0.children().filter_map(Operand::cast).nth(1)
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn function(&self) -> Option<Expr> {
    self.0.children().find_map(Expr::cast)
  }

  #[must_use]
  pub fn new(
    function: impl Into<Expr>,
    argument: impl Into<Operand>,
  ) -> Option<Self> {
    Self::quote(
      "$function $argument",
      &[
        ("function", ::langue::Splice::splice(&Into::<Expr>::into(function))),
        ("argument", ::langue::Splice::splice(&Into::<Operand>::into(argument))),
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

impl ::langue::AstNode for Apply {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Apply> for ::langue::SyntaxElement {
  fn from(node: Apply) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Apply {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! apply {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Apply::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Apply`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Select(::langue::SyntaxNode);

impl Select {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(66);

  #[must_use]
  pub fn attribute(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(43)))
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

impl ::langue::AstNode for Select {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Select> for ::langue::SyntaxElement {
  fn from(node: Select) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Select {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! select {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Select::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Select`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Import(::langue::SyntaxNode);

impl Import {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(67);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn path(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(40)))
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
  pub fn search(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(41)))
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

impl From<Import> for ::langue::SyntaxElement {
  fn from(node: Import) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Import {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! import {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Import::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Import`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Search(::langue::SyntaxNode);

impl Search {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(68);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn new(
    search: impl ::langue::Splice,
  ) -> Option<Self> {
    Self::quote(
      "$search",
      &[
        ("search", ::langue::Splice::splice(&search)),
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
  pub fn search(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(41)))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Search {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Search> for ::langue::SyntaxElement {
  fn from(node: Search) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Search {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! search {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Search::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Search`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Name(::langue::SyntaxNode);

impl Name {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(69);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(43)))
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
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(70);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(42)))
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
pub struct Path(::langue::SyntaxNode);

impl Path {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(71);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn new(
    path: impl ::langue::Splice,
  ) -> Option<Self> {
    Self::quote(
      "$path",
      &[
        ("path", ::langue::Splice::splice(&path)),
      ],
    )
  }

  #[must_use]
  pub fn path(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(40)))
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

impl ::langue::AstNode for Path {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Path> for ::langue::SyntaxElement {
  fn from(node: Path) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Path {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! path {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Path::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Path`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct String(::langue::SyntaxNode);

impl String {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(72);

  #[must_use]
  pub fn build(
    quote: impl ::langue::Splice,
    unquote: impl ::langue::Splice,
  ) -> StringBuilder {
    StringBuilder {
      parts: Vec::new(),
      quote: ::langue::Splice::splice(&quote),
      unquote: ::langue::Splice::splice(&unquote),
    }
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  pub fn parts(&self) -> impl Iterator<Item = Part> {
    self.0.children().filter_map(Part::cast)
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
  pub fn unquote(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(47)))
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

#[derive(Clone, Debug)]
pub struct StringBuilder {
  parts: Vec<::std::string::String>,
  quote: ::std::string::String,
  unquote: ::std::string::String,
}

impl StringBuilder {
  #[must_use]
  pub fn finish(self) -> Option<String> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    words.push("$quote".into());
    splices.push(("quote".into(), self.quote));
    for (index, value) in self.parts.into_iter().enumerate() {
      let name = format!("parts{index}");

      words.push(format!("${name}"));

      splices.push((name, value));
    }
    words.push("$unquote".into());
    splices.push(("unquote".into(), self.unquote));

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    String::quote(&::langue::spaced(&words), &splices)
  }

  #[must_use]
  pub fn parts(mut self, parts: impl IntoIterator<Item = impl Into<Part>>) -> Self {
    self
      .parts
      .extend(parts.into_iter().map(|value| ::langue::Splice::splice(&Into::<Part>::into(value))));
    self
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
pub struct Indented(::langue::SyntaxNode);

impl Indented {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(73);

  #[must_use]
  pub fn build(
    open: impl ::langue::Splice,
    close: impl ::langue::Splice,
  ) -> IndentedBuilder {
    IndentedBuilder {
      close: ::langue::Splice::splice(&close),
      open: ::langue::Splice::splice(&open),
      parts: Vec::new(),
    }
  }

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(50)))
  }

  #[must_use]
  pub fn open(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(49)))
  }

  pub fn parts(&self) -> impl Iterator<Item = Line> {
    self.0.children().filter_map(Line::cast)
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

impl ::langue::AstNode for Indented {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Indented> for ::langue::SyntaxElement {
  fn from(node: Indented) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct IndentedBuilder {
  close: ::std::string::String,
  open: ::std::string::String,
  parts: Vec<::std::string::String>,
}

impl IndentedBuilder {
  #[must_use]
  pub fn finish(self) -> Option<Indented> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    words.push("$open".into());
    splices.push(("open".into(), self.open));
    for (index, value) in self.parts.into_iter().enumerate() {
      let name = format!("parts{index}");

      words.push(format!("${name}"));

      splices.push((name, value));
    }
    words.push("$close".into());
    splices.push(("close".into(), self.close));

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    Indented::quote(&::langue::spaced(&words), &splices)
  }

  #[must_use]
  pub fn parts(mut self, parts: impl IntoIterator<Item = impl Into<Line>>) -> Self {
    self
      .parts
      .extend(parts.into_iter().map(|value| ::langue::Splice::splice(&Into::<Line>::into(value))));
    self
  }
}

impl ::langue::Splice for Indented {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! indented {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Indented::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Indented`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct List(::langue::SyntaxNode);

impl List {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(74);

  #[must_use]
  pub fn build() -> ListBuilder {
    ListBuilder {
      items: Vec::new(),
    }
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  pub fn items(&self) -> impl Iterator<Item = Operand> {
    self.0.children().filter_map(Operand::cast)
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
  items: Vec<::std::string::String>,
}

impl ListBuilder {
  #[must_use]
  pub fn finish(self) -> Option<List> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    words.push("[".into());
    for (index, value) in self.items.into_iter().enumerate() {
      let name = format!("items{index}");

      words.push(format!("${name}"));

      splices.push((name, value));
    }
    words.push("]".into());

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    List::quote(&::langue::spaced(&words), &splices)
  }

  #[must_use]
  pub fn items(mut self, items: impl IntoIterator<Item = impl Into<Operand>>) -> Self {
    self
      .items
      .extend(items.into_iter().map(|value| ::langue::Splice::splice(&Into::<Operand>::into(value))));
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
pub struct Set(::langue::SyntaxNode);

impl Set {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(75);

  pub fn attributes(&self) -> impl Iterator<Item = Attribute> {
    self.0.children().filter_map(Attribute::cast)
  }

  #[must_use]
  pub fn build(
    lbrace: impl ::langue::Splice,
    rbrace: impl ::langue::Splice,
  ) -> SetBuilder {
    SetBuilder {
      attributes: Vec::new(),
      lbrace: ::langue::Splice::splice(&lbrace),
      rbrace: ::langue::Splice::splice(&rbrace),
    }
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn lbrace(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(44)))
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
  pub fn rbrace(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(45)))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Set {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Set> for ::langue::SyntaxElement {
  fn from(node: Set) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct SetBuilder {
  attributes: Vec<::std::string::String>,
  lbrace: ::std::string::String,
  rbrace: ::std::string::String,
}

impl SetBuilder {
  #[must_use]
  pub fn attributes(mut self, attributes: impl IntoIterator<Item = impl Into<Attribute>>) -> Self {
    self
      .attributes
      .extend(attributes.into_iter().map(|value| ::langue::Splice::splice(&Into::<Attribute>::into(value))));
    self
  }

  #[must_use]
  pub fn finish(self) -> Option<Set> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    words.push("$lbrace".into());
    splices.push(("lbrace".into(), self.lbrace));
    for (index, value) in self.attributes.into_iter().enumerate() {
      let name = format!("attributes{index}");

      words.push(format!("${name}"));

      splices.push((name, value));
    }
    words.push("$rbrace".into());
    splices.push(("rbrace".into(), self.rbrace));

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    Set::quote(&::langue::spaced(&words), &splices)
  }
}

impl ::langue::Splice for Set {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! set {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Set::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Set`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Rec(::langue::SyntaxNode);

impl Rec {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(76);

  pub fn bindings(&self) -> impl Iterator<Item = Binding> {
    self.0.children().filter_map(Binding::cast)
  }

  #[must_use]
  pub fn build(
    lbrace: impl ::langue::Splice,
    rbrace: impl ::langue::Splice,
  ) -> RecBuilder {
    RecBuilder {
      bindings: Vec::new(),
      lbrace: ::langue::Splice::splice(&lbrace),
      rbrace: ::langue::Splice::splice(&rbrace),
    }
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn lbrace(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(44)))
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
  pub fn rbrace(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(45)))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Rec {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Rec> for ::langue::SyntaxElement {
  fn from(node: Rec) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct RecBuilder {
  bindings: Vec<::std::string::String>,
  lbrace: ::std::string::String,
  rbrace: ::std::string::String,
}

impl RecBuilder {
  #[must_use]
  pub fn bindings(mut self, bindings: impl IntoIterator<Item = impl Into<Binding>>) -> Self {
    self
      .bindings
      .extend(bindings.into_iter().map(|value| ::langue::Splice::splice(&Into::<Binding>::into(value))));
    self
  }

  #[must_use]
  pub fn finish(self) -> Option<Rec> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    words.push("rec".into());
    words.push("$lbrace".into());
    splices.push(("lbrace".into(), self.lbrace));
    for (index, value) in self.bindings.into_iter().enumerate() {
      let name = format!("bindings{index}");

      words.push(format!("${name}"));

      splices.push((name, value));
    }
    words.push("$rbrace".into());
    splices.push(("rbrace".into(), self.rbrace));

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    Rec::quote(&::langue::spaced(&words), &splices)
  }
}

impl ::langue::Splice for Rec {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! rec {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Rec::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Rec`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Paren(::langue::SyntaxNode);

impl Paren {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(77);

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
pub enum Operand {
  Indented(Indented),
  List(List),
  Name(Name),
  Number(Number),
  Paren(Paren),
  Path(Path),
  Rec(Rec),
  Search(Search),
  Select(Select),
  Set(Set),
  String(String),
}

impl Operand {
  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    match node.kind() {
      Indented::KIND => Indented::cast(node).map(Self::Indented),
      List::KIND => List::cast(node).map(Self::List),
      Name::KIND => Name::cast(node).map(Self::Name),
      Number::KIND => Number::cast(node).map(Self::Number),
      Paren::KIND => Paren::cast(node).map(Self::Paren),
      Path::KIND => Path::cast(node).map(Self::Path),
      Rec::KIND => Rec::cast(node).map(Self::Rec),
      Search::KIND => Search::cast(node).map(Self::Search),
      Select::KIND => Select::cast(node).map(Self::Select),
      Set::KIND => Set::cast(node).map(Self::Set),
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
      Self::Indented(node) => node.syntax(),
      Self::List(node) => node.syntax(),
      Self::Name(node) => node.syntax(),
      Self::Number(node) => node.syntax(),
      Self::Paren(node) => node.syntax(),
      Self::Path(node) => node.syntax(),
      Self::Rec(node) => node.syntax(),
      Self::Search(node) => node.syntax(),
      Self::Select(node) => node.syntax(),
      Self::Set(node) => node.syntax(),
      Self::String(node) => node.syntax(),
    }
  }
}

impl ::langue::AstNode for Operand {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Operand> for ::langue::SyntaxElement {
  fn from(node: Operand) -> Self {
    node.syntax().clone().into()
  }
}

impl From<Indented> for Operand {
  fn from(node: Indented) -> Self {
    Self::Indented(node)
  }
}

impl From<List> for Operand {
  fn from(node: List) -> Self {
    Self::List(node)
  }
}

impl From<Name> for Operand {
  fn from(node: Name) -> Self {
    Self::Name(node)
  }
}

impl From<Number> for Operand {
  fn from(node: Number) -> Self {
    Self::Number(node)
  }
}

impl From<Paren> for Operand {
  fn from(node: Paren) -> Self {
    Self::Paren(node)
  }
}

impl From<Path> for Operand {
  fn from(node: Path) -> Self {
    Self::Path(node)
  }
}

impl From<Rec> for Operand {
  fn from(node: Rec) -> Self {
    Self::Rec(node)
  }
}

impl From<Search> for Operand {
  fn from(node: Search) -> Self {
    Self::Search(node)
  }
}

impl From<Select> for Operand {
  fn from(node: Select) -> Self {
    Self::Select(node)
  }
}

impl From<Set> for Operand {
  fn from(node: Set) -> Self {
    Self::Set(node)
  }
}

impl From<String> for Operand {
  fn from(node: String) -> Self {
    Self::String(node)
  }
}

impl ::langue::Splice for Operand {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! operand {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Operand::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Operand`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Lambda(::langue::SyntaxNode);

impl Lambda {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(79);

  #[must_use]
  pub fn body(&self) -> Option<Expr> {
    self.0.children().find_map(Expr::cast)
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn new(
    parameter: impl Into<Parameter>,
    body: impl Into<Expr>,
  ) -> Option<Self> {
    Self::quote(
      "$parameter: $body",
      &[
        ("parameter", ::langue::Splice::splice(&Into::<Parameter>::into(parameter))),
        ("body", ::langue::Splice::splice(&Into::<Expr>::into(body))),
      ],
    )
  }

  #[must_use]
  pub fn parameter(&self) -> Option<Parameter> {
    self.0.children().find_map(Parameter::cast)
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
pub enum Parameter {
  Pattern(Pattern),
  Simple(Simple),
}

impl Parameter {
  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    match node.kind() {
      Pattern::KIND => Pattern::cast(node).map(Self::Pattern),
      Simple::KIND => Simple::cast(node).map(Self::Simple),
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
      Self::Pattern(node) => node.syntax(),
      Self::Simple(node) => node.syntax(),
    }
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

impl From<Parameter> for ::langue::SyntaxElement {
  fn from(node: Parameter) -> Self {
    node.syntax().clone().into()
  }
}

impl From<Pattern> for Parameter {
  fn from(node: Pattern) -> Self {
    Self::Pattern(node)
  }
}

impl From<Simple> for Parameter {
  fn from(node: Simple) -> Self {
    Self::Simple(node)
  }
}

impl ::langue::Splice for Parameter {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! parameter {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Parameter::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Parameter`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Simple(::langue::SyntaxNode);

impl Simple {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(81);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(43)))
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

impl ::langue::AstNode for Simple {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Simple> for ::langue::SyntaxElement {
  fn from(node: Simple) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Simple {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! simple {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Simple::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Simple`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Pattern(::langue::SyntaxNode);

impl Pattern {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(82);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  pub fn formals(&self) -> impl Iterator<Item = Formal> {
    self.0.children().filter_map(Formal::cast)
  }

  #[must_use]
  pub fn lbrace(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(44)))
  }

  #[must_use]
  pub fn name(&self) -> Option<::langue::SyntaxToken> {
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
  pub fn rbrace(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(45)))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Pattern {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Pattern> for ::langue::SyntaxElement {
  fn from(node: Pattern) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Pattern {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! pattern {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Pattern::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Pattern`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Formal(::langue::SyntaxNode);

impl Formal {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(83);

  #[must_use]
  pub fn build(
    name: impl ::langue::Splice,
  ) -> FormalBuilder {
    FormalBuilder {
      default: None,
      name: ::langue::Splice::splice(&name),
    }
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn default(&self) -> Option<Expr> {
    self.0.children().find_map(Expr::cast)
  }

  #[must_use]
  pub fn name(&self) -> Option<::langue::SyntaxToken> {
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

impl ::langue::AstNode for Formal {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Formal> for ::langue::SyntaxElement {
  fn from(node: Formal) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct FormalBuilder {
  default: Option<::std::string::String>,
  name: ::std::string::String,
}

impl FormalBuilder {
  #[must_use]
  pub fn default(mut self, default: impl Into<Expr>) -> Self {
    self.default = Some(::langue::Splice::splice(&Into::<Expr>::into(default)));
    self
  }

  #[must_use]
  pub fn finish(self) -> Option<Formal> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    words.push("$name".into());
    splices.push(("name".into(), self.name));
    if let Some(value) = self.default {
      words.push("?".into());
      words.push("$default".into());
      splices.push(("default".into(), value));
    }

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    Formal::quote(&::langue::spaced(&words), &splices)
  }
}

impl ::langue::Splice for Formal {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! formal {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Formal::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Formal`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct LetIn(::langue::SyntaxNode);

impl LetIn {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(84);

  #[must_use]
  pub fn bindings(&self) -> Option<Bindings> {
    self.0.children().find_map(Bindings::cast)
  }

  #[must_use]
  pub fn body(&self) -> Option<Expr> {
    self.0.children().find_map(Expr::cast)
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn new(
    bindings: impl Into<Bindings>,
    body: impl Into<Expr>,
  ) -> Option<Self> {
    Self::quote(
      "let $bindings in $body",
      &[
        ("bindings", ::langue::Splice::splice(&Into::<Bindings>::into(bindings))),
        ("body", ::langue::Splice::splice(&Into::<Expr>::into(body))),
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

impl ::langue::AstNode for LetIn {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<LetIn> for ::langue::SyntaxElement {
  fn from(node: LetIn) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for LetIn {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! let_in {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    LetIn::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `LetIn`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Bindings(::langue::SyntaxNode);

impl Bindings {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(85);

  pub fn bindings(&self) -> impl Iterator<Item = Binding> {
    self.0.children().filter_map(Binding::cast)
  }

  #[must_use]
  pub fn build() -> BindingsBuilder {
    BindingsBuilder {
      bindings: Vec::new(),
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
}

impl ::langue::AstNode for Bindings {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Bindings> for ::langue::SyntaxElement {
  fn from(node: Bindings) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct BindingsBuilder {
  bindings: Vec<::std::string::String>,
}

impl BindingsBuilder {
  #[must_use]
  pub fn bindings(mut self, bindings: impl IntoIterator<Item = impl Into<Binding>>) -> Self {
    self
      .bindings
      .extend(bindings.into_iter().map(|value| ::langue::Splice::splice(&Into::<Binding>::into(value))));
    self
  }

  #[must_use]
  pub fn finish(self) -> Option<Bindings> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    for (index, value) in self.bindings.into_iter().enumerate() {
      let name = format!("bindings{index}");

      words.push(format!("${name}"));

      splices.push((name, value));
    }

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    Bindings::quote(&::langue::spaced(&words), &splices)
  }
}

impl ::langue::Splice for Bindings {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! bindings {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Bindings::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Bindings`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Binding {
  Assign(Assign),
  Inherit(Inherit),
}

impl Binding {
  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    match node.kind() {
      Assign::KIND => Assign::cast(node).map(Self::Assign),
      Inherit::KIND => Inherit::cast(node).map(Self::Inherit),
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
      Self::Inherit(node) => node.syntax(),
    }
  }
}

impl ::langue::AstNode for Binding {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Binding> for ::langue::SyntaxElement {
  fn from(node: Binding) -> Self {
    node.syntax().clone().into()
  }
}

impl From<Assign> for Binding {
  fn from(node: Assign) -> Self {
    Self::Assign(node)
  }
}

impl From<Inherit> for Binding {
  fn from(node: Inherit) -> Self {
    Self::Inherit(node)
  }
}

impl ::langue::Splice for Binding {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! binding {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Binding::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Binding`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Assign(::langue::SyntaxNode);

impl Assign {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(87);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(43)))
  }

  #[must_use]
  pub fn new(
    name: impl ::langue::Splice,
    value: impl Into<Expr>,
  ) -> Option<Self> {
    Self::quote(
      "$name = $value;",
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
pub struct Inherit(::langue::SyntaxNode);

impl Inherit {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(88);

  #[must_use]
  pub fn build() -> InheritBuilder {
    InheritBuilder {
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
      .filter(|token| matches!(token.kind(), ::langue::SyntaxKind(43)))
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

impl ::langue::AstNode for Inherit {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Inherit> for ::langue::SyntaxElement {
  fn from(node: Inherit) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct InheritBuilder {
  names: Vec<::std::string::String>,
}

impl InheritBuilder {
  #[must_use]
  pub fn finish(self) -> Option<Inherit> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    words.push("inherit".into());
    for (index, value) in self.names.into_iter().enumerate() {
      let name = format!("names{index}");

      words.push(format!("${name}"));

      splices.push((name, value));
    }
    words.push(";".into());

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    Inherit::quote(&::langue::spaced(&words), &splices)
  }

  #[must_use]
  pub fn names(mut self, names: impl IntoIterator<Item = impl ::langue::Splice>) -> Self {
    self
      .names
      .extend(names.into_iter().map(|value| ::langue::Splice::splice(&value)));
    self
  }
}

impl ::langue::Splice for Inherit {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! inherit {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Inherit::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Inherit`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Attribute {
  Field(Field),
  Inherit(Inherit),
}

impl Attribute {
  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    match node.kind() {
      Field::KIND => Field::cast(node).map(Self::Field),
      Inherit::KIND => Inherit::cast(node).map(Self::Inherit),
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
      Self::Field(node) => node.syntax(),
      Self::Inherit(node) => node.syntax(),
    }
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

impl From<Attribute> for ::langue::SyntaxElement {
  fn from(node: Attribute) -> Self {
    node.syntax().clone().into()
  }
}

impl From<Field> for Attribute {
  fn from(node: Field) -> Self {
    Self::Field(node)
  }
}

impl From<Inherit> for Attribute {
  fn from(node: Inherit) -> Self {
    Self::Inherit(node)
  }
}

impl ::langue::Splice for Attribute {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! attribute {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Attribute::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Attribute`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Field(::langue::SyntaxNode);

impl Field {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(90);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(43)))
  }

  #[must_use]
  pub fn new(
    name: impl ::langue::Splice,
    value: impl Into<Expr>,
  ) -> Option<Self> {
    Self::quote(
      "$name = $value;",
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
pub enum Part {
  Interpolation(Interpolation),
  Text(Text),
}

impl Part {
  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    match node.kind() {
      Interpolation::KIND => Interpolation::cast(node).map(Self::Interpolation),
      Text::KIND => Text::cast(node).map(Self::Text),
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
      Self::Interpolation(node) => node.syntax(),
      Self::Text(node) => node.syntax(),
    }
  }
}

impl ::langue::AstNode for Part {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Part> for ::langue::SyntaxElement {
  fn from(node: Part) -> Self {
    node.syntax().clone().into()
  }
}

impl From<Interpolation> for Part {
  fn from(node: Interpolation) -> Self {
    Self::Interpolation(node)
  }
}

impl From<Text> for Part {
  fn from(node: Text) -> Self {
    Self::Text(node)
  }
}

impl ::langue::Splice for Part {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! part {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Part::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Part`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Text(::langue::SyntaxNode);

impl Text {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(92);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn lines(&self) -> Option<::langue::SyntaxToken> {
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

  #[must_use]
  pub fn text(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(48)))
  }
}

impl ::langue::AstNode for Text {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Text> for ::langue::SyntaxElement {
  fn from(node: Text) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Text {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! text {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Text::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Text`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Interpolation(::langue::SyntaxNode);

impl Interpolation {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(93);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn expr(&self) -> Option<Expr> {
    self.0.children().find_map(Expr::cast)
  }

  #[must_use]
  pub fn interpolate(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(52)))
  }

  #[must_use]
  pub fn new(
    interpolate: impl ::langue::Splice,
    expr: impl Into<Expr>,
    rbrace: impl ::langue::Splice,
  ) -> Option<Self> {
    Self::quote(
      "$interpolate $expr $rbrace",
      &[
        ("interpolate", ::langue::Splice::splice(&interpolate)),
        ("expr", ::langue::Splice::splice(&Into::<Expr>::into(expr))),
        ("rbrace", ::langue::Splice::splice(&rbrace)),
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
  pub fn rbrace(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(45)))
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

impl From<Interpolation> for ::langue::SyntaxElement {
  fn from(node: Interpolation) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Interpolation {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! interpolation {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Interpolation::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Interpolation`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Line {
  Interpolation(Interpolation),
  Text(Text),
}

impl Line {
  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    match node.kind() {
      Interpolation::KIND => Interpolation::cast(node).map(Self::Interpolation),
      Text::KIND => Text::cast(node).map(Self::Text),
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
      Self::Interpolation(node) => node.syntax(),
      Self::Text(node) => node.syntax(),
    }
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

impl From<Line> for ::langue::SyntaxElement {
  fn from(node: Line) -> Self {
    node.syntax().clone().into()
  }
}

impl From<Interpolation> for Line {
  fn from(node: Interpolation) -> Self {
    Self::Interpolation(node)
  }
}

impl From<Text> for Line {
  fn from(node: Text) -> Self {
    Self::Text(node)
  }
}

impl ::langue::Splice for Line {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}
