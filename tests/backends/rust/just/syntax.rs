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

#[must_use]
pub fn language() -> &'static ::langue::Language {
  static LANGUAGE: ::std::sync::OnceLock<::langue::Language> =
    ::std::sync::OnceLock::new();

  LANGUAGE.get_or_init(|| {
    "grammar just;\n\nkind recipe: hoisted;\nkind variable: hoisted;\nkind parameter: sequential;\n\nmode body;\n\ntoken name = /[A-Za-z_][A-Za-z0-9_-]*/;\ntoken string = /'[^']*'|\"([^\"\\\\]|\\\\.)*\"/ @highlight(string);\ntoken backtick = /`[^`]*`/ @highlight(string);\ntoken indent = /(\\r?\\n[ \\t]*)*\\r?\\n[ \\t]+/ @push(body);\ntoken newline = /(\\r?\\n[ \\t]*)+/;\ntoken text = /[^{\\n]+|\\{/ @mode(body);\ntoken continuation = /(\\r?\\n[ \\t]*)*\\r?\\n[ \\t]+/ @mode(body);\ntoken dedent = /(\\r?\\n[ \\t]*)+/ @mode(body) @pop;\ntoken open = /\\{\\{/ @mode(body) @push(default) @highlight(operator);\ntoken close = /\\}\\}/ @pop @highlight(operator);\ntrivia whitespace = /[ \\t]+/;\ntrivia comment = /#[^\\n]*/ @highlight(comment);\n\nJustfile =\n  (Alias | Assignment | Attribute | Import | Module | Recipe | Setting | newline)*;\n\nAlias = 'alias' name:name @def(recipe) ':=' target:name @ref(recipe) (newline | eof);\nAssignment = 'export'? name:name @def(variable) ':=' value:Expression (newline | eof);\nAttribute = '[' names:name (',' name)* ']' (newline | eof);\nImport = 'import' '?'? path:string (newline | eof);\nModule = 'mod' '?'? name:name path:string? (newline | eof);\nSetting =\n  'set' name:name (':=' value:(Expression | '[' Arguments? ']'))? (newline | eof);\n\nRecipe @scope =\n  '@'? name:name @def(recipe, outer) parameters:Parameter* ':'\n  dependencies:Dependency* ('&&' Dependency*)?\n  (newline | eof | body:Body);\n\nBody = indent Line (continuation Line)* (dedent | eof);\nLine = (text | Interpolation)+;\nInterpolation = open Expression close;\n\nParameter =\n  ('+' | '*')? '$'? name:name @def(parameter) ('=' default:Expression)?;\n\nDependency =\n  | name:name @ref(recipe)\n  | '(' name:name @ref(recipe) arguments:Argument* ')';\n\nArgument =\n  | string\n  | backtick\n  | name @ref(variable | parameter)\n  | '(' Expression ')';\n\nExpression =\n  | Concat: lhs:Expression op:'+' rhs:Expression @prec(1, left)\n  | Join: lhs:Expression op:'/' rhs:Expression @prec(1, left)\n  | Conditional:\n    'if' lhs:Expression op:('==' | '!=' | '=~') rhs:Expression\n    '{' then:Expression '}' 'else' '{' otherwise:Expression '}'\n  | Call: function:name '(' arguments:Arguments? ')'\n  | Variable: name @ref(variable | parameter)\n  | String: string\n  | Backtick: backtick\n  | Group: '(' Expression ')';\n\nArguments = Expression (',' Expression)*;\n"
      .parse::<::langue::Language>()
      .expect("grammar is valid")
  })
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

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    let node = language().quote(template, splices, Self::cast)?;

    let text = ::langue::format_node(language(), node.syntax()).ok()?;

    language().quote(&text, &[], Self::cast)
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

impl From<Justfile> for ::langue::SyntaxElement {
  fn from(node: Justfile) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Justfile {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! justfile {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Justfile::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Justfile`"))
  };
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

impl From<Alias> for ::langue::SyntaxElement {
  fn from(node: Alias) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Alias {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! alias {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Alias::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Alias`"))
  };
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

impl From<Assignment> for ::langue::SyntaxElement {
  fn from(node: Assignment) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Assignment {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! assignment {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Assignment::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Assignment`"))
  };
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

impl ::langue::AstNode for Module {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Module> for ::langue::SyntaxElement {
  fn from(node: Module) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Module {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! module {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Module::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Module`"))
  };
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

impl ::langue::AstNode for Setting {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Setting> for ::langue::SyntaxElement {
  fn from(node: Setting) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Setting {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! setting {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Setting::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Setting`"))
  };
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

impl ::langue::AstNode for Recipe {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Recipe> for ::langue::SyntaxElement {
  fn from(node: Recipe) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Recipe {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! recipe {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Recipe::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Recipe`"))
  };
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

impl ::langue::AstNode for Body {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Body> for ::langue::SyntaxElement {
  fn from(node: Body) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Body {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! body {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Body::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Body`"))
  };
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

impl From<Line> for ::langue::SyntaxElement {
  fn from(node: Line) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Line {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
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
  pub fn new(
    open: impl ::langue::Splice,
    expression: impl Into<Expression>,
    close: impl ::langue::Splice,
  ) -> Option<Self> {
    Self::quote(
      "$open $expression $close",
      &[
        ("open", ::langue::Splice::splice(&open)),
        ("expression", ::langue::Splice::splice(&Into::<Expression>::into(expression))),
        ("close", ::langue::Splice::splice(&close)),
      ],
    )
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

impl ::langue::AstNode for Dependency {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Dependency> for ::langue::SyntaxElement {
  fn from(node: Dependency) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Dependency {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! dependency {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Dependency::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Dependency`"))
  };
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

impl From<Argument> for ::langue::SyntaxElement {
  fn from(node: Argument) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Argument {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! argument {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Argument::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Argument`"))
  };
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

impl From<Expression> for ::langue::SyntaxElement {
  fn from(node: Expression) -> Self {
    node.syntax().clone().into()
  }
}

impl From<Backtick> for Expression {
  fn from(node: Backtick) -> Self {
    Self::Backtick(node)
  }
}

impl From<Call> for Expression {
  fn from(node: Call) -> Self {
    Self::Call(node)
  }
}

impl From<Concat> for Expression {
  fn from(node: Concat) -> Self {
    Self::Concat(node)
  }
}

impl From<Conditional> for Expression {
  fn from(node: Conditional) -> Self {
    Self::Conditional(node)
  }
}

impl From<Group> for Expression {
  fn from(node: Group) -> Self {
    Self::Group(node)
  }
}

impl From<Join> for Expression {
  fn from(node: Join) -> Self {
    Self::Join(node)
  }
}

impl From<String> for Expression {
  fn from(node: String) -> Self {
    Self::String(node)
  }
}

impl From<Variable> for Expression {
  fn from(node: Variable) -> Self {
    Self::Variable(node)
  }
}

impl ::langue::Splice for Expression {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! expression {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Expression::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Expression`"))
  };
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
  pub fn new(
    lhs: impl Into<Expression>,
    op: impl ::langue::Splice,
    rhs: impl Into<Expression>,
  ) -> Option<Self> {
    Self::quote(
      "$lhs $op $rhs",
      &[
        ("lhs", ::langue::Splice::splice(&Into::<Expression>::into(lhs))),
        ("op", ::langue::Splice::splice(&op)),
        ("rhs", ::langue::Splice::splice(&Into::<Expression>::into(rhs))),
      ],
    )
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
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    let node = language().quote(template, splices, Self::cast)?;

    let text = ::langue::format_node(language(), node.syntax()).ok()?;

    language().quote(&text, &[], Self::cast)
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

impl From<Concat> for ::langue::SyntaxElement {
  fn from(node: Concat) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Concat {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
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
  pub fn new(
    lhs: impl Into<Expression>,
    op: impl ::langue::Splice,
    rhs: impl Into<Expression>,
  ) -> Option<Self> {
    Self::quote(
      "$lhs $op $rhs",
      &[
        ("lhs", ::langue::Splice::splice(&Into::<Expression>::into(lhs))),
        ("op", ::langue::Splice::splice(&op)),
        ("rhs", ::langue::Splice::splice(&Into::<Expression>::into(rhs))),
      ],
    )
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
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    let node = language().quote(template, splices, Self::cast)?;

    let text = ::langue::format_node(language(), node.syntax()).ok()?;

    language().quote(&text, &[], Self::cast)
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

impl From<Join> for ::langue::SyntaxElement {
  fn from(node: Join) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Join {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! join {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Join::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Join`"))
  };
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
  pub fn new(
    lhs: impl Into<Expression>,
    op: impl ::langue::Splice,
    rhs: impl Into<Expression>,
    then: impl Into<Expression>,
    otherwise: impl Into<Expression>,
  ) -> Option<Self> {
    Self::quote(
      "if $lhs $op $rhs { $then } else { $otherwise }",
      &[
        ("lhs", ::langue::Splice::splice(&Into::<Expression>::into(lhs))),
        ("op", ::langue::Splice::splice(&op)),
        ("rhs", ::langue::Splice::splice(&Into::<Expression>::into(rhs))),
        ("then", ::langue::Splice::splice(&Into::<Expression>::into(then))),
        ("otherwise", ::langue::Splice::splice(&Into::<Expression>::into(otherwise))),
      ],
    )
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
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    let node = language().quote(template, splices, Self::cast)?;

    let text = ::langue::format_node(language(), node.syntax()).ok()?;

    language().quote(&text, &[], Self::cast)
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

impl From<Conditional> for ::langue::SyntaxElement {
  fn from(node: Conditional) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Conditional {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! conditional {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Conditional::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Conditional`"))
  };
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
  pub fn build(
    function: impl ::langue::Splice,
  ) -> CallBuilder {
    CallBuilder {
      arguments: None,
      function: ::langue::Splice::splice(&function),
    }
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
  function: ::std::string::String,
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

    words.push("$function".into());
    splices.push(("function".into(), self.function));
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

impl ::langue::AstNode for Variable {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Variable> for ::langue::SyntaxElement {
  fn from(node: Variable) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Variable {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! variable {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Variable::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Variable`"))
  };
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
  pub fn new(
    backtick: impl ::langue::Splice,
  ) -> Option<Self> {
    Self::quote(
      "$backtick",
      &[
        ("backtick", ::langue::Splice::splice(&backtick)),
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

impl ::langue::AstNode for Backtick {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Backtick> for ::langue::SyntaxElement {
  fn from(node: Backtick) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Backtick {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! backtick {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Backtick::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Backtick`"))
  };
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
  pub fn new(
    expression: impl Into<Expression>,
  ) -> Option<Self> {
    Self::quote(
      "($expression)",
      &[
        ("expression", ::langue::Splice::splice(&Into::<Expression>::into(expression))),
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

impl ::langue::AstNode for Group {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Group> for ::langue::SyntaxElement {
  fn from(node: Group) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Group {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! group {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Group::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Group`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Arguments(::langue::SyntaxNode);

impl Arguments {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(65);

  #[must_use]
  pub fn build() -> ArgumentsBuilder {
    ArgumentsBuilder {
      expressions: Vec::new(),
    }
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  pub fn expressions(&self) -> impl Iterator<Item = Expression> {
    self.0.children().filter_map(Expression::cast)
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
  expressions: Vec<::std::string::String>,
}

impl ArgumentsBuilder {
  #[must_use]
  pub fn expressions(mut self, expressions: impl IntoIterator<Item = impl Into<Expression>>) -> Self {
    self
      .expressions
      .extend(expressions.into_iter().map(|value| ::langue::Splice::splice(&Into::<Expression>::into(value))));
    self
  }

  #[must_use]
  pub fn finish(self) -> Option<Arguments> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    for (index, value) in self.expressions.into_iter().enumerate() {
      if index > 0 {
        words.push(",".into());
      }

      let name = format!("expressions{index}");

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
