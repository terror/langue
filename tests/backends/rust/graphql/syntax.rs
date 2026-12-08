pub mod token {
  pub const NAME: ::langue::SyntaxKind = ::langue::SyntaxKind(25);
  pub const STRING: ::langue::SyntaxKind = ::langue::SyntaxKind(26);
  pub const NUMBER: ::langue::SyntaxKind = ::langue::SyntaxKind(27);
  pub const WHITESPACE: ::langue::SyntaxKind = ::langue::SyntaxKind(28);
  pub const COMMENT: ::langue::SyntaxKind = ::langue::SyntaxKind(29);
}

#[must_use]
pub fn language() -> &'static ::langue::Language {
  static LANGUAGE: ::std::sync::OnceLock<::langue::Language> =
    ::std::sync::OnceLock::new();

  LANGUAGE.get_or_init(|| {
    "grammar graphql;\n\nkind type: hoisted @builtin(Boolean | Float | ID | Int | String);\n\ntoken name = /[_A-Za-z][_0-9A-Za-z]*/ @contextual;\ntoken string = /\"([^\"\\\\]|\\\\.)*\"/ @highlight(string);\ntoken number = /-?[0-9]+(\\.[0-9]+)?/ @highlight(number);\ntrivia whitespace = /[\\s,]+/;\ntrivia comment = /#[^\\n]*/ @highlight(comment);\n\nDocument = Definition*;\n\nDefinition =\n  | Schema: 'schema' '{' operations:OperationType* '}'\n  | Scalar: 'scalar' name:name @def(type)\n  | Object:\n    'type' name:name @def(type) interfaces:Implements?\n    '{' fields:FieldDefinition* '}'\n  | Interface:\n    'interface' name:name @def(type) interfaces:Implements?\n    '{' fields:FieldDefinition* '}'\n  | Union: 'union' name:name @def(type) '=' '|'? members:UnionMembers\n  | Enum: 'enum' name:name @def(type) '{' values:name* '}'\n  | Input: 'input' name:name @def(type) '{' fields:InputValue* '}';\n\nOperationType = operation:name ':' type:name @ref(type);\nImplements = 'implements' '&'? name @ref(type) ('&' name @ref(type))*;\nUnionMembers = name @ref(type) ('|' name @ref(type))*;\nFieldDefinition = name:name arguments:Arguments? ':' type:Type;\nArguments = '(' InputValue* ')';\nInputValue = name:name ':' type:Type ('=' default:Value)?;\n\nType =\n  | ListType: '[' item:Type ']' '!'?\n  | NamedType: name @ref(type) '!'?;\n\nValue =\n  | String: string\n  | Number: number\n  | True: 'true'\n  | False: 'false'\n  | Null: 'null'\n  | EnumValue: name\n  | List: '[' Value* ']'\n  | ObjectValue: '{' ObjectField* '}';\n\nObjectField = name:name ':' value:Value;\n"
      .parse::<::langue::Language>()
      .expect("grammar is valid")
  })
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Document(::langue::SyntaxNode);

impl Document {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(30);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  pub fn definitions(&self) -> impl Iterator<Item = Definition> {
    self.0.children().filter_map(Definition::cast)
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    language().quote(template, splices, Self::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Document {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl ::langue::Splice for Document {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! document {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Document::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Document`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Definition {
  Enum(Enum),
  Input(Input),
  Interface(Interface),
  Object(Object),
  Scalar(Scalar),
  Schema(Schema),
  Union(Union),
}

impl Definition {
  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    match node.kind() {
      Enum::KIND => Enum::cast(node).map(Self::Enum),
      Input::KIND => Input::cast(node).map(Self::Input),
      Interface::KIND => Interface::cast(node).map(Self::Interface),
      Object::KIND => Object::cast(node).map(Self::Object),
      Scalar::KIND => Scalar::cast(node).map(Self::Scalar),
      Schema::KIND => Schema::cast(node).map(Self::Schema),
      Union::KIND => Union::cast(node).map(Self::Union),
      _ => None,
    }
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    language().quote(template, splices, Self::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    match self {
      Self::Enum(node) => node.syntax(),
      Self::Input(node) => node.syntax(),
      Self::Interface(node) => node.syntax(),
      Self::Object(node) => node.syntax(),
      Self::Scalar(node) => node.syntax(),
      Self::Schema(node) => node.syntax(),
      Self::Union(node) => node.syntax(),
    }
  }
}

impl ::langue::AstNode for Definition {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl ::langue::Splice for Definition {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! definition {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Definition::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Definition`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Schema(::langue::SyntaxNode);

impl Schema {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(32);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  pub fn operations(&self) -> impl Iterator<Item = OperationType> {
    self.0.children().filter_map(OperationType::cast)
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    language().quote(template, splices, Self::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Schema {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl ::langue::Splice for Schema {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! schema {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Schema::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Schema`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Scalar(::langue::SyntaxNode);

impl Scalar {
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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(25)))
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    language().quote(template, splices, Self::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Scalar {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl ::langue::Splice for Scalar {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! scalar {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Scalar::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Scalar`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Object(::langue::SyntaxNode);

impl Object {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(34);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  pub fn fields(&self) -> impl Iterator<Item = FieldDefinition> {
    self.0.children().filter_map(FieldDefinition::cast)
  }

  #[must_use]
  pub fn interfaces(&self) -> Option<Implements> {
    self.0.children().find_map(Implements::cast)
  }

  #[must_use]
  pub fn name(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(25)))
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    language().quote(template, splices, Self::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Object {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl ::langue::Splice for Object {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! object {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Object::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Object`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Interface(::langue::SyntaxNode);

impl Interface {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(35);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  pub fn fields(&self) -> impl Iterator<Item = FieldDefinition> {
    self.0.children().filter_map(FieldDefinition::cast)
  }

  #[must_use]
  pub fn interfaces(&self) -> Option<Implements> {
    self.0.children().find_map(Implements::cast)
  }

  #[must_use]
  pub fn name(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(25)))
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    language().quote(template, splices, Self::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Interface {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl ::langue::Splice for Interface {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! interface {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Interface::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Interface`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Union(::langue::SyntaxNode);

impl Union {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(36);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn members(&self) -> Option<UnionMembers> {
    self.0.children().find_map(UnionMembers::cast)
  }

  #[must_use]
  pub fn name(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(25)))
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    language().quote(template, splices, Self::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Union {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl ::langue::Splice for Union {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! union {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Union::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Union`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Enum(::langue::SyntaxNode);

impl Enum {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(37);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(25)))
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    language().quote(template, splices, Self::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }

  pub fn values(&self) -> impl Iterator<Item = ::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .filter(|token| matches!(token.kind(), ::langue::SyntaxKind(25)))
      .skip(1)
  }
}

impl ::langue::AstNode for Enum {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl ::langue::Splice for Enum {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Input(::langue::SyntaxNode);

impl Input {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(38);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  pub fn fields(&self) -> impl Iterator<Item = InputValue> {
    self.0.children().filter_map(InputValue::cast)
  }

  #[must_use]
  pub fn name(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(25)))
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    language().quote(template, splices, Self::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Input {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl ::langue::Splice for Input {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! input {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Input::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Input`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct OperationType(::langue::SyntaxNode);

impl OperationType {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(39);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn operation(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(25)))
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    language().quote(template, splices, Self::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }

  #[must_use]
  pub fn r#type(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .filter(|token| matches!(token.kind(), ::langue::SyntaxKind(25)))
      .nth(1)
  }
}

impl ::langue::AstNode for OperationType {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl ::langue::Splice for OperationType {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! operation_type {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    OperationType::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `OperationType`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Implements(::langue::SyntaxNode);

impl Implements {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(40);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  pub fn names(&self) -> impl Iterator<Item = ::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .filter(|token| matches!(token.kind(), ::langue::SyntaxKind(25)))
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    language().quote(template, splices, Self::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Implements {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl ::langue::Splice for Implements {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! implements {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Implements::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Implements`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct UnionMembers(::langue::SyntaxNode);

impl UnionMembers {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(41);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  pub fn names(&self) -> impl Iterator<Item = ::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .filter(|token| matches!(token.kind(), ::langue::SyntaxKind(25)))
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    language().quote(template, splices, Self::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for UnionMembers {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl ::langue::Splice for UnionMembers {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! union_members {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    UnionMembers::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `UnionMembers`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct FieldDefinition(::langue::SyntaxNode);

impl FieldDefinition {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(42);

  #[must_use]
  pub fn arguments(&self) -> Option<Arguments> {
    self.0.children().find_map(Arguments::cast)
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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(25)))
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    language().quote(template, splices, Self::cast)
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

impl ::langue::AstNode for FieldDefinition {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl ::langue::Splice for FieldDefinition {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! field_definition {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    FieldDefinition::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `FieldDefinition`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Arguments(::langue::SyntaxNode);

impl Arguments {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(43);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  pub fn input_values(&self) -> impl Iterator<Item = InputValue> {
    self.0.children().filter_map(InputValue::cast)
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    language().quote(template, splices, Self::cast)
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

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct InputValue(::langue::SyntaxNode);

impl InputValue {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(44);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn default(&self) -> Option<Value> {
    self.0.children().find_map(Value::cast)
  }

  #[must_use]
  pub fn name(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(25)))
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    language().quote(template, splices, Self::cast)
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

impl ::langue::AstNode for InputValue {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl ::langue::Splice for InputValue {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! input_value {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    InputValue::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `InputValue`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Type {
  ListType(ListType),
  NamedType(NamedType),
}

impl Type {
  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    match node.kind() {
      ListType::KIND => ListType::cast(node).map(Self::ListType),
      NamedType::KIND => NamedType::cast(node).map(Self::NamedType),
      _ => None,
    }
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    language().quote(template, splices, Self::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    match self {
      Self::ListType(node) => node.syntax(),
      Self::NamedType(node) => node.syntax(),
    }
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

impl ::langue::Splice for Type {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct ListType(::langue::SyntaxNode);

impl ListType {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(46);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn item(&self) -> Option<Type> {
    self.0.children().find_map(Type::cast)
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    language().quote(template, splices, Self::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for ListType {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl ::langue::Splice for ListType {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! list_type {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    ListType::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `ListType`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct NamedType(::langue::SyntaxNode);

impl NamedType {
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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(25)))
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    language().quote(template, splices, Self::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for NamedType {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl ::langue::Splice for NamedType {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! named_type {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    NamedType::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `NamedType`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Value {
  EnumValue(EnumValue),
  False(False),
  List(List),
  Null(Null),
  Number(Number),
  ObjectValue(ObjectValue),
  String(String),
  True(True),
}

impl Value {
  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    match node.kind() {
      EnumValue::KIND => EnumValue::cast(node).map(Self::EnumValue),
      False::KIND => False::cast(node).map(Self::False),
      List::KIND => List::cast(node).map(Self::List),
      Null::KIND => Null::cast(node).map(Self::Null),
      Number::KIND => Number::cast(node).map(Self::Number),
      ObjectValue::KIND => ObjectValue::cast(node).map(Self::ObjectValue),
      String::KIND => String::cast(node).map(Self::String),
      True::KIND => True::cast(node).map(Self::True),
      _ => None,
    }
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    language().quote(template, splices, Self::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    match self {
      Self::EnumValue(node) => node.syntax(),
      Self::False(node) => node.syntax(),
      Self::List(node) => node.syntax(),
      Self::Null(node) => node.syntax(),
      Self::Number(node) => node.syntax(),
      Self::ObjectValue(node) => node.syntax(),
      Self::String(node) => node.syntax(),
      Self::True(node) => node.syntax(),
    }
  }
}

impl ::langue::AstNode for Value {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl ::langue::Splice for Value {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! value {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Value::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Value`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct String(::langue::SyntaxNode);

impl String {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(49);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    language().quote(template, splices, Self::cast)
  }

  #[must_use]
  pub fn string(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(26)))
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
pub struct Number(::langue::SyntaxNode);

impl Number {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(50);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(27)))
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    language().quote(template, splices, Self::cast)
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
pub struct True(::langue::SyntaxNode);

impl True {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(51);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    language().quote(template, splices, Self::cast)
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

impl ::langue::Splice for True {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct False(::langue::SyntaxNode);

impl False {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(52);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    language().quote(template, splices, Self::cast)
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

impl ::langue::Splice for False {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Null(::langue::SyntaxNode);

impl Null {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(53);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    language().quote(template, splices, Self::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Null {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl ::langue::Splice for Null {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! null {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Null::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Null`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct EnumValue(::langue::SyntaxNode);

impl EnumValue {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(54);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(25)))
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    language().quote(template, splices, Self::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for EnumValue {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl ::langue::Splice for EnumValue {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! enum_value {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    EnumValue::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `EnumValue`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct List(::langue::SyntaxNode);

impl List {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(55);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    language().quote(template, splices, Self::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }

  pub fn values(&self) -> impl Iterator<Item = Value> {
    self.0.children().filter_map(Value::cast)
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
pub struct ObjectValue(::langue::SyntaxNode);

impl ObjectValue {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(56);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  pub fn object_fields(&self) -> impl Iterator<Item = ObjectField> {
    self.0.children().filter_map(ObjectField::cast)
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    language().quote(template, splices, Self::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for ObjectValue {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl ::langue::Splice for ObjectValue {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! object_value {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    ObjectValue::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `ObjectValue`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct ObjectField(::langue::SyntaxNode);

impl ObjectField {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(57);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(25)))
  }

  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    language().quote(template, splices, Self::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }

  #[must_use]
  pub fn value(&self) -> Option<Value> {
    self.0.children().find_map(Value::cast)
  }
}

impl ::langue::AstNode for ObjectField {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl ::langue::Splice for ObjectField {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! object_field {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    ObjectField::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `ObjectField`"))
  };
}
