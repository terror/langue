pub mod token {
  pub const NAME: ::langue::SyntaxKind = ::langue::SyntaxKind(5);
  pub const EQUALS: ::langue::SyntaxKind = ::langue::SyntaxKind(6);
  pub const TEXT: ::langue::SyntaxKind = ::langue::SyntaxKind(7);
  pub const END: ::langue::SyntaxKind = ::langue::SyntaxKind(8);
  pub const WHITESPACE: ::langue::SyntaxKind = ::langue::SyntaxKind(9);
  pub const BLANK: ::langue::SyntaxKind = ::langue::SyntaxKind(10);
  pub const COMMENT: ::langue::SyntaxKind = ::langue::SyntaxKind(11);
}

#[must_use]
pub fn language() -> &'static ::langue::Language {
  static LANGUAGE: ::std::sync::OnceLock<::langue::Language> =
    ::std::sync::OnceLock::new();

  LANGUAGE.get_or_init(|| {
    "grammar ini;\n\nmode value;\n\ntoken name = /[^\\s=\\[\\];#]+/;\ntoken equals = /=/ @push(value);\ntoken text = /[^ \\t\\n][^\\n]*/ @mode(value) @highlight(string);\ntoken end = /\\n/ @mode(value) @pop;\ntrivia whitespace = /\\s+/;\ntrivia blank = /[ \\t]+/ @mode(value);\ntrivia comment = /[;#][^\\n]*/;\n\nFile = Item*;\nItem @inline = Section | Property;\nSection = '[' name:name ']';\nProperty = key:name equals value:text? end?;\n"
      .parse::<::langue::Language>()
      .expect("grammar is valid")
  })
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct File(::langue::SyntaxNode);

impl File {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(12);

  #[must_use]
  pub fn build() -> FileBuilder {
    FileBuilder {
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
  items: Vec<::std::string::String>,
}

impl FileBuilder {
  #[must_use]
  pub fn finish(self) -> Option<File> {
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

    File::quote(&::langue::spaced(&words), &splices)
  }

  #[must_use]
  pub fn items(mut self, items: impl IntoIterator<Item = impl Into<Item>>) -> Self {
    self
      .items
      .extend(items.into_iter().map(|value| ::langue::Splice::splice(&Into::<Item>::into(value))));
    self
  }
}

impl ::langue::Splice for File {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Item {
  Property(Property),
  Section(Section),
}

impl Item {
  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    match node.kind() {
      Property::KIND => Property::cast(node).map(Self::Property),
      Section::KIND => Section::cast(node).map(Self::Section),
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
      Self::Property(node) => node.syntax(),
      Self::Section(node) => node.syntax(),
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

impl From<Property> for Item {
  fn from(node: Property) -> Self {
    Self::Property(node)
  }
}

impl From<Section> for Item {
  fn from(node: Section) -> Self {
    Self::Section(node)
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
pub struct Section(::langue::SyntaxNode);

impl Section {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(14);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(5)))
  }

  #[must_use]
  pub fn new(
    name: impl ::langue::Splice,
  ) -> Option<Self> {
    Self::quote(
      "[$name]",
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

impl ::langue::AstNode for Section {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Section> for ::langue::SyntaxElement {
  fn from(node: Section) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Section {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! section {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Section::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Section`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Property(::langue::SyntaxNode);

impl Property {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(15);

  #[must_use]
  pub fn build(
    key: impl ::langue::Splice,
    equals: impl ::langue::Splice,
  ) -> PropertyBuilder {
    PropertyBuilder {
      end: None,
      equals: ::langue::Splice::splice(&equals),
      key: ::langue::Splice::splice(&key),
      value: None,
    }
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn end(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(8)))
  }

  #[must_use]
  pub fn equals(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(6)))
  }

  #[must_use]
  pub fn key(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(5)))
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
  pub fn value(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(7)))
  }
}

impl ::langue::AstNode for Property {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Property> for ::langue::SyntaxElement {
  fn from(node: Property) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct PropertyBuilder {
  end: Option<::std::string::String>,
  equals: ::std::string::String,
  key: ::std::string::String,
  value: Option<::std::string::String>,
}

impl PropertyBuilder {
  #[must_use]
  pub fn end(mut self, end: impl ::langue::Splice) -> Self {
    self.end = Some(::langue::Splice::splice(&end));
    self
  }

  #[must_use]
  pub fn finish(self) -> Option<Property> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    words.push("$key".into());
    splices.push(("key".into(), self.key));
    words.push("$equals".into());
    splices.push(("equals".into(), self.equals));
    if let Some(value) = self.value {
      words.push("$value".into());
      splices.push(("value".into(), value));
    }
    if let Some(value) = self.end {
      words.push("$end".into());
      splices.push(("end".into(), value));
    }

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    Property::quote(&::langue::spaced(&words), &splices)
  }

  #[must_use]
  pub fn value(mut self, value: impl ::langue::Splice) -> Self {
    self.value = Some(::langue::Splice::splice(&value));
    self
  }
}

impl ::langue::Splice for Property {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! property {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Property::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Property`"))
  };
}
