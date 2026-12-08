pub mod token {
  pub const DATETIME: ::langue::SyntaxKind = ::langue::SyntaxKind(12);
  pub const TIME: ::langue::SyntaxKind = ::langue::SyntaxKind(13);
  pub const INTEGER: ::langue::SyntaxKind = ::langue::SyntaxKind(14);
  pub const FLOAT: ::langue::SyntaxKind = ::langue::SyntaxKind(15);
  pub const BARE: ::langue::SyntaxKind = ::langue::SyntaxKind(16);
  pub const MULTILINE: ::langue::SyntaxKind = ::langue::SyntaxKind(17);
  pub const STRING: ::langue::SyntaxKind = ::langue::SyntaxKind(18);
  pub const MULTILINE_LITERAL: ::langue::SyntaxKind = ::langue::SyntaxKind(19);
  pub const LITERAL: ::langue::SyntaxKind = ::langue::SyntaxKind(20);
  pub const WHITESPACE: ::langue::SyntaxKind = ::langue::SyntaxKind(21);
  pub const COMMENT: ::langue::SyntaxKind = ::langue::SyntaxKind(22);
}

#[must_use]
pub fn language() -> &'static ::langue::Language {
  static LANGUAGE: ::std::sync::OnceLock<::langue::Language> =
    ::std::sync::OnceLock::new();

  LANGUAGE.get_or_init(|| {
    "grammar toml;\n\ntoken datetime = /[0-9]{4}-[0-9]{2}-[0-9]{2}([Tt ][0-9]{2}:[0-9]{2}:[0-9]{2}(\\.[0-9]+)?([Zz]|[+-][0-9]{2}:[0-9]{2})?)?/ @highlight(number);\ntoken time = /[0-9]{2}:[0-9]{2}:[0-9]{2}(\\.[0-9]+)?/ @highlight(number);\ntoken integer = /[+-]?(0x[0-9A-Fa-f_]+|0o[0-7_]+|0b[01_]+|[0-9][0-9_]*)/ @highlight(number);\ntoken float = /[+-]?([0-9][0-9_]*(\\.[0-9_]+)?([eE][+-]?[0-9_]+)?|inf|nan)/ @highlight(number);\ntoken bare = /[A-Za-z0-9_-]+/ @contextual;\ntoken multiline = /\"\"\"([^\"\\\\]|\\\\(.|\\n)|\"[^\"]|\"\"[^\"])*\"\"\"/ @highlight(string);\ntoken string = /\"([^\"\\\\\\n]|\\\\.)*\"/ @highlight(string);\ntoken multiline_literal = /'''([^']|'[^']|''[^'])*'''/ @highlight(string);\ntoken literal = /'[^'\\n]*'/ @highlight(string);\ntrivia whitespace = /\\s+/;\ntrivia comment = /#[^\\n]*/;\n\nDocument = Item*;\nItem @inline = Pair | Table | ArrayTable;\nTable = '[' key:Key ']';\nArrayTable = '[' '[' @immediate key:Key ']' ']' @immediate;\nPair = key:Key '=' value:Value;\nKey = Simple ('.' Simple)*;\nSimple @inline = bare | string | literal | integer;\nValue =\n  | String: (string | multiline | literal | multiline_literal)\n  | Integer: integer\n  | Float: float\n  | DateTime: (datetime | time)\n  | True: 'true'\n  | False: 'false'\n  | Array: '[' (Value (',' Value)* ','?)? ']'\n  | InlineTable: '{' (Pair (',' Pair)*)? '}';\n"
      .parse::<::langue::Language>()
      .expect("grammar is valid")
  })
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Document(::langue::SyntaxNode);

impl Document {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(23);

  #[must_use]
  pub fn build() -> DocumentBuilder {
    DocumentBuilder {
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

impl ::langue::AstNode for Document {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Document> for ::langue::SyntaxElement {
  fn from(node: Document) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct DocumentBuilder {
  items: Vec<::std::string::String>,
}

impl DocumentBuilder {
  #[must_use]
  pub fn finish(self) -> Option<Document> {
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

    Document::quote(&::langue::spaced(&words), &splices)
  }

  #[must_use]
  pub fn items(mut self, items: impl IntoIterator<Item = impl Into<Item>>) -> Self {
    self
      .items
      .extend(items.into_iter().map(|value| ::langue::Splice::splice(&Into::<Item>::into(value))));
    self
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
pub enum Item {
  ArrayTable(ArrayTable),
  Pair(Pair),
  Table(Table),
}

impl Item {
  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    match node.kind() {
      ArrayTable::KIND => ArrayTable::cast(node).map(Self::ArrayTable),
      Pair::KIND => Pair::cast(node).map(Self::Pair),
      Table::KIND => Table::cast(node).map(Self::Table),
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
      Self::ArrayTable(node) => node.syntax(),
      Self::Pair(node) => node.syntax(),
      Self::Table(node) => node.syntax(),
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

impl From<ArrayTable> for Item {
  fn from(node: ArrayTable) -> Self {
    Self::ArrayTable(node)
  }
}

impl From<Pair> for Item {
  fn from(node: Pair) -> Self {
    Self::Pair(node)
  }
}

impl From<Table> for Item {
  fn from(node: Table) -> Self {
    Self::Table(node)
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
pub struct Table(::langue::SyntaxNode);

impl Table {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(25);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn key(&self) -> Option<Key> {
    self.0.children().find_map(Key::cast)
  }

  #[must_use]
  pub fn new(
    key: impl Into<Key>,
  ) -> Option<Self> {
    Self::quote(
      "[$key]",
      &[
        ("key", ::langue::Splice::splice(&Into::<Key>::into(key))),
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
pub struct ArrayTable(::langue::SyntaxNode);

impl ArrayTable {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(26);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn key(&self) -> Option<Key> {
    self.0.children().find_map(Key::cast)
  }

  #[must_use]
  pub fn new(
    key: impl Into<Key>,
  ) -> Option<Self> {
    Self::quote(
      "[[$key]]",
      &[
        ("key", ::langue::Splice::splice(&Into::<Key>::into(key))),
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

impl ::langue::AstNode for ArrayTable {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<ArrayTable> for ::langue::SyntaxElement {
  fn from(node: ArrayTable) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for ArrayTable {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! array_table {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    ArrayTable::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `ArrayTable`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Pair(::langue::SyntaxNode);

impl Pair {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(27);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn key(&self) -> Option<Key> {
    self.0.children().find_map(Key::cast)
  }

  #[must_use]
  pub fn new(
    key: impl Into<Key>,
    value: impl Into<Value>,
  ) -> Option<Self> {
    Self::quote(
      "$key = $value",
      &[
        ("key", ::langue::Splice::splice(&Into::<Key>::into(key))),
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

impl ::langue::AstNode for Pair {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Pair> for ::langue::SyntaxElement {
  fn from(node: Pair) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Pair {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! pair {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Pair::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Pair`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Key(::langue::SyntaxNode);

impl Key {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(28);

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

impl ::langue::AstNode for Key {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Key> for ::langue::SyntaxElement {
  fn from(node: Key) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Key {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! key {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Key::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Key`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Value {
  Array(Array),
  DateTime(DateTime),
  False(False),
  Float(Float),
  InlineTable(InlineTable),
  Integer(Integer),
  String(String),
  True(True),
}

impl Value {
  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    match node.kind() {
      Array::KIND => Array::cast(node).map(Self::Array),
      DateTime::KIND => DateTime::cast(node).map(Self::DateTime),
      False::KIND => False::cast(node).map(Self::False),
      Float::KIND => Float::cast(node).map(Self::Float),
      InlineTable::KIND => InlineTable::cast(node).map(Self::InlineTable),
      Integer::KIND => Integer::cast(node).map(Self::Integer),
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
      Self::DateTime(node) => node.syntax(),
      Self::False(node) => node.syntax(),
      Self::Float(node) => node.syntax(),
      Self::InlineTable(node) => node.syntax(),
      Self::Integer(node) => node.syntax(),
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

impl From<DateTime> for Value {
  fn from(node: DateTime) -> Self {
    Self::DateTime(node)
  }
}

impl From<False> for Value {
  fn from(node: False) -> Self {
    Self::False(node)
  }
}

impl From<Float> for Value {
  fn from(node: Float) -> Self {
    Self::Float(node)
  }
}

impl From<InlineTable> for Value {
  fn from(node: InlineTable) -> Self {
    Self::InlineTable(node)
  }
}

impl From<Integer> for Value {
  fn from(node: Integer) -> Self {
    Self::Integer(node)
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
pub struct String(::langue::SyntaxNode);

impl String {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(31);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn literal(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(20)))
  }

  #[must_use]
  pub fn multiline(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(17)))
  }

  #[must_use]
  pub fn multiline_literal(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(19)))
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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(18)))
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
pub struct Integer(::langue::SyntaxNode);

impl Integer {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(32);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn integer(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(14)))
  }

  #[must_use]
  pub fn new(
    integer: impl ::langue::Splice,
  ) -> Option<Self> {
    Self::quote(
      "$integer",
      &[
        ("integer", ::langue::Splice::splice(&integer)),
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

impl ::langue::AstNode for Integer {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Integer> for ::langue::SyntaxElement {
  fn from(node: Integer) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Integer {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! integer {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Integer::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Integer`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Float(::langue::SyntaxNode);

impl Float {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(33);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn float(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(15)))
  }

  #[must_use]
  pub fn new(
    float: impl ::langue::Splice,
  ) -> Option<Self> {
    Self::quote(
      "$float",
      &[
        ("float", ::langue::Splice::splice(&float)),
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

impl ::langue::AstNode for Float {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Float> for ::langue::SyntaxElement {
  fn from(node: Float) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Float {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! float {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Float::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Float`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct DateTime(::langue::SyntaxNode);

impl DateTime {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(34);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn datetime(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(12)))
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
  pub fn time(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(13)))
  }
}

impl ::langue::AstNode for DateTime {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<DateTime> for ::langue::SyntaxElement {
  fn from(node: DateTime) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for DateTime {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! date_time {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    DateTime::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `DateTime`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct True(::langue::SyntaxNode);

impl True {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(35);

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
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(36);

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
pub struct Array(::langue::SyntaxNode);

impl Array {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(37);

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
pub struct InlineTable(::langue::SyntaxNode);

impl InlineTable {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(38);

  #[must_use]
  pub fn build() -> InlineTableBuilder {
    InlineTableBuilder {
      pairs: Vec::new(),
    }
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  pub fn pairs(&self) -> impl Iterator<Item = Pair> {
    self.0.children().filter_map(Pair::cast)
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

impl ::langue::AstNode for InlineTable {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<InlineTable> for ::langue::SyntaxElement {
  fn from(node: InlineTable) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct InlineTableBuilder {
  pairs: Vec<::std::string::String>,
}

impl InlineTableBuilder {
  #[must_use]
  pub fn finish(self) -> Option<InlineTable> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    words.push("{".into());
    for (index, value) in self.pairs.into_iter().enumerate() {
      if index > 0 {
        words.push(",".into());
      }

      let name = format!("pairs{index}");

      words.push(format!("${name}"));

      splices.push((name, value));
    }
    words.push("}".into());

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    InlineTable::quote(&::langue::spaced(&words), &splices)
  }

  #[must_use]
  pub fn pairs(mut self, pairs: impl IntoIterator<Item = impl Into<Pair>>) -> Self {
    self
      .pairs
      .extend(pairs.into_iter().map(|value| ::langue::Splice::splice(&Into::<Pair>::into(value))));
    self
  }
}

impl ::langue::Splice for InlineTable {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! inline_table {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    InlineTable::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `InlineTable`"))
  };
}
