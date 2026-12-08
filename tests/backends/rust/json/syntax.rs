pub mod token {
  pub const STRING: ::langue::SyntaxKind = ::langue::SyntaxKind(12);
  pub const NUMBER: ::langue::SyntaxKind = ::langue::SyntaxKind(13);
  pub const WHITESPACE: ::langue::SyntaxKind = ::langue::SyntaxKind(14);
}

#[must_use]
pub fn language() -> &'static ::langue::Language {
  static LANGUAGE: ::std::sync::OnceLock<::langue::Language> =
    ::std::sync::OnceLock::new();

  LANGUAGE.get_or_init(|| {
    "grammar json;\n\ntoken string = /\"([^\"\\\\]|\\\\.)*\"/ @highlight(string);\ntoken number = /-?(0|[1-9][0-9]*)(\\.[0-9]+)?([eE][+-]?[0-9]+)?/ @highlight(number);\ntrivia whitespace = /\\s+/;\n\nValue =\n  | Object: '{' members:MemberList? '}'\n  | Array: '[' elements:ElementList? ']'\n  | String: string\n  | Number: number\n  | True: 'true'\n  | False: 'false'\n  | Null: 'null';\nMemberList = Member (',' Member)*;\nMember = key:string ':' value:Value;\nElementList = Value (',' Value)*;\n"
      .parse::<::langue::Language>()
      .expect("grammar is valid")
  })
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Value {
  Array(Array),
  False(False),
  Null(Null),
  Number(Number),
  Object(Object),
  String(String),
  True(True),
}

impl Value {
  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    match node.kind() {
      Array::KIND => Array::cast(node).map(Self::Array),
      False::KIND => False::cast(node).map(Self::False),
      Null::KIND => Null::cast(node).map(Self::Null),
      Number::KIND => Number::cast(node).map(Self::Number),
      Object::KIND => Object::cast(node).map(Self::Object),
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
    let node = language().quote(template, splices, Self::cast)?;

    let text = ::langue::format_node(language(), node.syntax()).ok()?;

    language().quote(&text, &[], Self::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    match self {
      Self::Array(node) => node.syntax(),
      Self::False(node) => node.syntax(),
      Self::Null(node) => node.syntax(),
      Self::Number(node) => node.syntax(),
      Self::Object(node) => node.syntax(),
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

impl From<Value> for ::langue::SyntaxElement {
  fn from(node: Value) -> Self {
    node.syntax().clone().into()
  }
}

impl From<Array> for Value {
  fn from(node: Array) -> Self {
    Self::Array(node)
  }
}

impl From<False> for Value {
  fn from(node: False) -> Self {
    Self::False(node)
  }
}

impl From<Null> for Value {
  fn from(node: Null) -> Self {
    Self::Null(node)
  }
}

impl From<Number> for Value {
  fn from(node: Number) -> Self {
    Self::Number(node)
  }
}

impl From<Object> for Value {
  fn from(node: Object) -> Self {
    Self::Object(node)
  }
}

impl From<String> for Value {
  fn from(node: String) -> Self {
    Self::String(node)
  }
}

impl From<True> for Value {
  fn from(node: True) -> Self {
    Self::True(node)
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
pub struct Object(::langue::SyntaxNode);

impl Object {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(16);

  #[must_use]
  pub fn build() -> ObjectBuilder {
    ObjectBuilder {
      members: None,
    }
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn members(&self) -> Option<MemberList> {
    self.0.children().find_map(MemberList::cast)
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

impl ::langue::AstNode for Object {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Object> for ::langue::SyntaxElement {
  fn from(node: Object) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct ObjectBuilder {
  members: Option<::std::string::String>,
}

impl ObjectBuilder {
  #[must_use]
  pub fn finish(self) -> Option<Object> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    words.push("{".into());
    if let Some(value) = self.members {
      words.push("$members".into());
      splices.push(("members".into(), value));
    }
    words.push("}".into());

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    Object::quote(&::langue::spaced(&words), &splices)
  }

  #[must_use]
  pub fn members(mut self, members: impl Into<MemberList>) -> Self {
    self.members = Some(::langue::Splice::splice(&Into::<MemberList>::into(members)));
    self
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
pub struct Array(::langue::SyntaxNode);

impl Array {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(17);

  #[must_use]
  pub fn build() -> ArrayBuilder {
    ArrayBuilder {
      elements: None,
    }
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn elements(&self) -> Option<ElementList> {
    self.0.children().find_map(ElementList::cast)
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

impl ::langue::AstNode for Array {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Array> for ::langue::SyntaxElement {
  fn from(node: Array) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct ArrayBuilder {
  elements: Option<::std::string::String>,
}

impl ArrayBuilder {
  #[must_use]
  pub fn elements(mut self, elements: impl Into<ElementList>) -> Self {
    self.elements = Some(::langue::Splice::splice(&Into::<ElementList>::into(elements)));
    self
  }

  #[must_use]
  pub fn finish(self) -> Option<Array> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    words.push("[".into());
    if let Some(value) = self.elements {
      words.push("$elements".into());
      splices.push(("elements".into(), value));
    }
    words.push("]".into());

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    Array::quote(&::langue::spaced(&words), &splices)
  }
}

impl ::langue::Splice for Array {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! array {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Array::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Array`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct String(::langue::SyntaxNode);

impl String {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(18);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(12)))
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
pub struct Number(::langue::SyntaxNode);

impl Number {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(19);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(13)))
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
pub struct True(::langue::SyntaxNode);

impl True {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(20);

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
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(21);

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
pub struct Null(::langue::SyntaxNode);

impl Null {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(22);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn new(
  ) -> Option<Self> {
    Self::quote(
      "null",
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

impl ::langue::AstNode for Null {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Null> for ::langue::SyntaxElement {
  fn from(node: Null) -> Self {
    node.syntax().clone().into()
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
pub struct MemberList(::langue::SyntaxNode);

impl MemberList {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(23);

  #[must_use]
  pub fn build() -> MemberListBuilder {
    MemberListBuilder {
      members: Vec::new(),
    }
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  pub fn members(&self) -> impl Iterator<Item = Member> {
    self.0.children().filter_map(Member::cast)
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

impl ::langue::AstNode for MemberList {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<MemberList> for ::langue::SyntaxElement {
  fn from(node: MemberList) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct MemberListBuilder {
  members: Vec<::std::string::String>,
}

impl MemberListBuilder {
  #[must_use]
  pub fn finish(self) -> Option<MemberList> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    for (index, value) in self.members.into_iter().enumerate() {
      if index > 0 {
        words.push(",".into());
      }

      let name = format!("members{index}");

      words.push(format!("${name}"));

      splices.push((name, value));
    }

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    MemberList::quote(&::langue::spaced(&words), &splices)
  }

  #[must_use]
  pub fn members(mut self, members: impl IntoIterator<Item = impl Into<Member>>) -> Self {
    self
      .members
      .extend(members.into_iter().map(|value| ::langue::Splice::splice(&Into::<Member>::into(value))));
    self
  }
}

impl ::langue::Splice for MemberList {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! member_list {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    MemberList::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `MemberList`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Member(::langue::SyntaxNode);

impl Member {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(24);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(12)))
  }

  #[must_use]
  pub fn new(
    key: impl ::langue::Splice,
    value: impl Into<Value>,
  ) -> Option<Self> {
    Self::quote(
      "$key: $value",
      &[
        ("key", ::langue::Splice::splice(&key)),
        ("value", ::langue::Splice::splice(&Into::<Value>::into(value))),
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
  pub fn value(&self) -> Option<Value> {
    self.0.children().find_map(Value::cast)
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
pub struct ElementList(::langue::SyntaxNode);

impl ElementList {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(25);

  #[must_use]
  pub fn build() -> ElementListBuilder {
    ElementListBuilder {
      values: Vec::new(),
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

  pub fn values(&self) -> impl Iterator<Item = Value> {
    self.0.children().filter_map(Value::cast)
  }
}

impl ::langue::AstNode for ElementList {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<ElementList> for ::langue::SyntaxElement {
  fn from(node: ElementList) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct ElementListBuilder {
  values: Vec<::std::string::String>,
}

impl ElementListBuilder {
  #[must_use]
  pub fn finish(self) -> Option<ElementList> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    for (index, value) in self.values.into_iter().enumerate() {
      if index > 0 {
        words.push(",".into());
      }

      let name = format!("values{index}");

      words.push(format!("${name}"));

      splices.push((name, value));
    }

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    ElementList::quote(&::langue::spaced(&words), &splices)
  }

  #[must_use]
  pub fn values(mut self, values: impl IntoIterator<Item = impl Into<Value>>) -> Self {
    self
      .values
      .extend(values.into_iter().map(|value| ::langue::Splice::splice(&Into::<Value>::into(value))));
    self
  }
}

impl ::langue::Splice for ElementList {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! element_list {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    ElementList::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `ElementList`"))
  };
}
