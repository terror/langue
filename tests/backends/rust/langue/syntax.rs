pub mod token {
  pub const NAME: ::langue::SyntaxKind = ::langue::SyntaxKind(26);
  pub const ANNOTATION: ::langue::SyntaxKind = ::langue::SyntaxKind(27);
  pub const ANNOTATION_CALL: ::langue::SyntaxKind = ::langue::SyntaxKind(28);
  pub const LITERAL: ::langue::SyntaxKind = ::langue::SyntaxKind(29);
  pub const REGEX: ::langue::SyntaxKind = ::langue::SyntaxKind(30);
  pub const NUMBER: ::langue::SyntaxKind = ::langue::SyntaxKind(31);
  pub const WHITESPACE: ::langue::SyntaxKind = ::langue::SyntaxKind(32);
  pub const COMMENT: ::langue::SyntaxKind = ::langue::SyntaxKind(33);
}

#[must_use]
pub fn language() -> &'static ::langue::Language {
  static LANGUAGE: ::std::sync::OnceLock<::langue::Language> =
    ::std::sync::OnceLock::new();

  LANGUAGE.get_or_init(|| {
    "grammar langue;\n\nkind type: hoisted;\nkind variable: hoisted @builtin(eof);\nkind namespace: hoisted;\n\ntoken name = /[A-Za-z_][A-Za-z0-9_]*/ @contextual;\ntoken annotation = /@[A-Za-z_][A-Za-z0-9_]*/ @highlight(decorator);\ntoken annotation_call = /@[A-Za-z_][A-Za-z0-9_]*\\(/ @highlight(decorator);\ntoken literal = /'([^'\\\\\\n]|\\\\.)*'/ @highlight(string);\ntoken regex = /\\/([^\\/\\\\\\n]|\\\\.)+\\// @highlight(regexp);\ntoken number = /[0-9]+/ @highlight(number);\ntrivia whitespace = /\\s+/;\ntrivia comment = /\\/\\/[^\\n]*/ @highlight(comment);\n\nFile = Header? Item*;\n\nHeader = 'grammar' name ';';\n\nItem @inline = Import | Indent | Kind | Language | Layout | Mode | Token | Rule;\n\nImport = 'import' path:literal ';';\n\nLanguage = 'language' name '=' path:literal ';';\n\nIndent = 'indent' width:number ';';\n\nKind =\n  'kind' name:name @def(namespace) ':' visibility:('hoisted' | 'sequential')\n  annotations:Annotation* ';';\n\nLayout =\n  'layout' name:name @def(variable) ':' layout:('indent' | 'dedent' | 'newline')\n  ';';\n\nMode = 'mode' name:name @def(namespace) annotations:Annotation* ';';\n\nToken =\n  ('token' | 'trivia') name:name @def(variable) '=' regex:regex\n  annotations:Annotation* ';';\n\nRule @scope =\n  name:name @def(type, outer) annotations:Annotation* '='\n  '|'? Alternative ('|' Alternative)* ';';\n\nAlternative = Element+;\n\nElement =\n  (name ':')* item:Primary operator:('*' | '+' | '?')?\n  annotations:Annotation*;\n\nPrimary =\n  | Reference: name @ref(type | variable)\n  | Literal: literal\n  | Group: '(' '|'? Alternative ('|' Alternative)* ')';\n\nAnnotation = annotation | annotation_call Argument (',' Argument)* ')';\n\nArgument = (name ':')? (name | number) ('|' (name | number))*;\n"
      .parse::<::langue::Language>()
      .expect("grammar is valid")
  })
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct File(::langue::SyntaxNode);

impl File {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(34);

  #[must_use]
  pub fn build() -> FileBuilder {
    FileBuilder {
      header: None,
      items: Vec::new(),
    }
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn header(&self) -> Option<Header> {
    self.0.children().find_map(Header::cast)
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
  header: Option<::std::string::String>,
  items: Vec<::std::string::String>,
}

impl FileBuilder {
  #[must_use]
  pub fn finish(self) -> Option<File> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    if let Some(value) = self.header {
      words.push("$header".into());
      splices.push(("header".into(), value));
    }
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
  pub fn header(mut self, header: impl Into<Header>) -> Self {
    self.header = Some(::langue::Splice::splice(&Into::<Header>::into(header)));
    self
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
pub struct Header(::langue::SyntaxNode);

impl Header {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(35);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(26)))
  }

  #[must_use]
  pub fn new(
    name: impl ::langue::Splice,
  ) -> Option<Self> {
    Self::quote(
      "grammar $name;",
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

impl ::langue::AstNode for Header {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Header> for ::langue::SyntaxElement {
  fn from(node: Header) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Header {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! header {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Header::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Header`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Item {
  Import(Import),
  Indent(Indent),
  Kind(Kind),
  Language(Language),
  Layout(Layout),
  Mode(Mode),
  Rule(Rule),
  Token(Token),
}

impl Item {
  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    match node.kind() {
      Import::KIND => Import::cast(node).map(Self::Import),
      Indent::KIND => Indent::cast(node).map(Self::Indent),
      Kind::KIND => Kind::cast(node).map(Self::Kind),
      Language::KIND => Language::cast(node).map(Self::Language),
      Layout::KIND => Layout::cast(node).map(Self::Layout),
      Mode::KIND => Mode::cast(node).map(Self::Mode),
      Rule::KIND => Rule::cast(node).map(Self::Rule),
      Token::KIND => Token::cast(node).map(Self::Token),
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
      Self::Import(node) => node.syntax(),
      Self::Indent(node) => node.syntax(),
      Self::Kind(node) => node.syntax(),
      Self::Language(node) => node.syntax(),
      Self::Layout(node) => node.syntax(),
      Self::Mode(node) => node.syntax(),
      Self::Rule(node) => node.syntax(),
      Self::Token(node) => node.syntax(),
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

impl From<Import> for Item {
  fn from(node: Import) -> Self {
    Self::Import(node)
  }
}

impl From<Indent> for Item {
  fn from(node: Indent) -> Self {
    Self::Indent(node)
  }
}

impl From<Kind> for Item {
  fn from(node: Kind) -> Self {
    Self::Kind(node)
  }
}

impl From<Language> for Item {
  fn from(node: Language) -> Self {
    Self::Language(node)
  }
}

impl From<Layout> for Item {
  fn from(node: Layout) -> Self {
    Self::Layout(node)
  }
}

impl From<Mode> for Item {
  fn from(node: Mode) -> Self {
    Self::Mode(node)
  }
}

impl From<Rule> for Item {
  fn from(node: Rule) -> Self {
    Self::Rule(node)
  }
}

impl From<Token> for Item {
  fn from(node: Token) -> Self {
    Self::Token(node)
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
pub struct Import(::langue::SyntaxNode);

impl Import {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(37);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn new(
    path: impl ::langue::Splice,
  ) -> Option<Self> {
    Self::quote(
      "import $path;",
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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(29)))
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
pub struct Language(::langue::SyntaxNode);

impl Language {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(38);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(26)))
  }

  #[must_use]
  pub fn new(
    name: impl ::langue::Splice,
    path: impl ::langue::Splice,
  ) -> Option<Self> {
    Self::quote(
      "language $name = $path;",
      &[
        ("name", ::langue::Splice::splice(&name)),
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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(29)))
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

impl ::langue::AstNode for Language {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Language> for ::langue::SyntaxElement {
  fn from(node: Language) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Language {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! language {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Language::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Language`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Indent(::langue::SyntaxNode);

impl Indent {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(39);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn new(
    width: impl ::langue::Splice,
  ) -> Option<Self> {
    Self::quote(
      "indent $width;",
      &[
        ("width", ::langue::Splice::splice(&width)),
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
  pub fn width(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(31)))
  }
}

impl ::langue::AstNode for Indent {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Indent> for ::langue::SyntaxElement {
  fn from(node: Indent) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Indent {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! indent {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Indent::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Indent`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Kind(::langue::SyntaxNode);

impl Kind {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(40);

  pub fn annotations(&self) -> impl Iterator<Item = Annotation> {
    self.0.children().filter_map(Annotation::cast)
  }

  #[must_use]
  pub fn build(
    name: impl ::langue::Splice,
    visibility: impl ::langue::Splice,
  ) -> KindBuilder {
    KindBuilder {
      annotations: Vec::new(),
      name: ::langue::Splice::splice(&name),
      visibility: ::langue::Splice::splice(&visibility),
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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(26)))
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
  pub fn visibility(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(11..=12)))
  }
}

impl ::langue::AstNode for Kind {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Kind> for ::langue::SyntaxElement {
  fn from(node: Kind) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct KindBuilder {
  annotations: Vec<::std::string::String>,
  name: ::std::string::String,
  visibility: ::std::string::String,
}

impl KindBuilder {
  #[must_use]
  pub fn annotations(mut self, annotations: impl IntoIterator<Item = impl Into<Annotation>>) -> Self {
    self
      .annotations
      .extend(annotations.into_iter().map(|value| ::langue::Splice::splice(&Into::<Annotation>::into(value))));
    self
  }

  #[must_use]
  pub fn finish(self) -> Option<Kind> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    words.push("kind".into());
    words.push("$name".into());
    splices.push(("name".into(), self.name));
    words.push(":".into());
    words.push("$visibility".into());
    splices.push(("visibility".into(), self.visibility));
    for (index, value) in self.annotations.into_iter().enumerate() {
      let name = format!("annotations{index}");

      words.push(format!("${name}"));

      splices.push((name, value));
    }
    words.push(";".into());

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    Kind::quote(&::langue::spaced(&words), &splices)
  }
}

impl ::langue::Splice for Kind {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! kind {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Kind::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Kind`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Layout(::langue::SyntaxNode);

impl Layout {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(41);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn layout(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(8 | 14..=15)))
  }

  #[must_use]
  pub fn name(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(26)))
  }

  #[must_use]
  pub fn new(
    name: impl ::langue::Splice,
    layout: impl ::langue::Splice,
  ) -> Option<Self> {
    Self::quote(
      "layout $name: $layout;",
      &[
        ("name", ::langue::Splice::splice(&name)),
        ("layout", ::langue::Splice::splice(&layout)),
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

impl ::langue::AstNode for Layout {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Layout> for ::langue::SyntaxElement {
  fn from(node: Layout) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Layout {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! layout {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Layout::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Layout`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Mode(::langue::SyntaxNode);

impl Mode {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(42);

  pub fn annotations(&self) -> impl Iterator<Item = Annotation> {
    self.0.children().filter_map(Annotation::cast)
  }

  #[must_use]
  pub fn build(
    name: impl ::langue::Splice,
  ) -> ModeBuilder {
    ModeBuilder {
      annotations: Vec::new(),
      name: ::langue::Splice::splice(&name),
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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(26)))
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

impl ::langue::AstNode for Mode {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Mode> for ::langue::SyntaxElement {
  fn from(node: Mode) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct ModeBuilder {
  annotations: Vec<::std::string::String>,
  name: ::std::string::String,
}

impl ModeBuilder {
  #[must_use]
  pub fn annotations(mut self, annotations: impl IntoIterator<Item = impl Into<Annotation>>) -> Self {
    self
      .annotations
      .extend(annotations.into_iter().map(|value| ::langue::Splice::splice(&Into::<Annotation>::into(value))));
    self
  }

  #[must_use]
  pub fn finish(self) -> Option<Mode> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    words.push("mode".into());
    words.push("$name".into());
    splices.push(("name".into(), self.name));
    for (index, value) in self.annotations.into_iter().enumerate() {
      let name = format!("annotations{index}");

      words.push(format!("${name}"));

      splices.push((name, value));
    }
    words.push(";".into());

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    Mode::quote(&::langue::spaced(&words), &splices)
  }
}

impl ::langue::Splice for Mode {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! mode {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Mode::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Mode`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Token(::langue::SyntaxNode);

impl Token {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(43);

  pub fn annotations(&self) -> impl Iterator<Item = Annotation> {
    self.0.children().filter_map(Annotation::cast)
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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(26)))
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
  pub fn regex(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(30)))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Token {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Token> for ::langue::SyntaxElement {
  fn from(node: Token) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Token {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! token {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Token::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Token`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Rule(::langue::SyntaxNode);

impl Rule {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(44);

  pub fn alternatives(&self) -> impl Iterator<Item = Alternative> {
    self.0.children().filter_map(Alternative::cast)
  }

  pub fn annotations(&self) -> impl Iterator<Item = Annotation> {
    self.0.children().filter_map(Annotation::cast)
  }

  #[must_use]
  pub fn build(
    name: impl ::langue::Splice,
  ) -> RuleBuilder {
    RuleBuilder {
      alternatives: Vec::new(),
      annotations: Vec::new(),
      name: ::langue::Splice::splice(&name),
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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(26)))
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

impl ::langue::AstNode for Rule {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Rule> for ::langue::SyntaxElement {
  fn from(node: Rule) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct RuleBuilder {
  alternatives: Vec<::std::string::String>,
  annotations: Vec<::std::string::String>,
  name: ::std::string::String,
}

impl RuleBuilder {
  #[must_use]
  pub fn alternatives(mut self, alternatives: impl IntoIterator<Item = impl Into<Alternative>>) -> Self {
    self
      .alternatives
      .extend(alternatives.into_iter().map(|value| ::langue::Splice::splice(&Into::<Alternative>::into(value))));
    self
  }

  #[must_use]
  pub fn annotations(mut self, annotations: impl IntoIterator<Item = impl Into<Annotation>>) -> Self {
    self
      .annotations
      .extend(annotations.into_iter().map(|value| ::langue::Splice::splice(&Into::<Annotation>::into(value))));
    self
  }

  #[must_use]
  pub fn finish(self) -> Option<Rule> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    words.push("$name".into());
    splices.push(("name".into(), self.name));
    for (index, value) in self.annotations.into_iter().enumerate() {
      let name = format!("annotations{index}");

      words.push(format!("${name}"));

      splices.push((name, value));
    }
    words.push("=".into());
    for (index, value) in self.alternatives.into_iter().enumerate() {
      if index > 0 {
        words.push("|".into());
      }

      let name = format!("alternatives{index}");

      words.push(format!("${name}"));

      splices.push((name, value));
    }
    words.push(";".into());

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    Rule::quote(&::langue::spaced(&words), &splices)
  }
}

impl ::langue::Splice for Rule {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! rule {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Rule::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Rule`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Alternative(::langue::SyntaxNode);

impl Alternative {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(45);

  #[must_use]
  pub fn build() -> AlternativeBuilder {
    AlternativeBuilder {
      elements: Vec::new(),
    }
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  pub fn elements(&self) -> impl Iterator<Item = Element> {
    self.0.children().filter_map(Element::cast)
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

impl ::langue::AstNode for Alternative {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Alternative> for ::langue::SyntaxElement {
  fn from(node: Alternative) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct AlternativeBuilder {
  elements: Vec<::std::string::String>,
}

impl AlternativeBuilder {
  #[must_use]
  pub fn elements(mut self, elements: impl IntoIterator<Item = impl Into<Element>>) -> Self {
    self
      .elements
      .extend(elements.into_iter().map(|value| ::langue::Splice::splice(&Into::<Element>::into(value))));
    self
  }

  #[must_use]
  pub fn finish(self) -> Option<Alternative> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    for (index, value) in self.elements.into_iter().enumerate() {
      let name = format!("elements{index}");

      words.push(format!("${name}"));

      splices.push((name, value));
    }

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    Alternative::quote(&::langue::spaced(&words), &splices)
  }
}

impl ::langue::Splice for Alternative {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! alternative {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Alternative::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Alternative`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Element(::langue::SyntaxNode);

impl Element {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(46);

  pub fn annotations(&self) -> impl Iterator<Item = Annotation> {
    self.0.children().filter_map(Annotation::cast)
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn item(&self) -> Option<Primary> {
    self.0.children().find_map(Primary::cast)
  }

  pub fn names(&self) -> impl Iterator<Item = ::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .filter(|token| matches!(token.kind(), ::langue::SyntaxKind(26)))
  }

  #[must_use]
  pub fn operator(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(20..=22)))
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

impl ::langue::AstNode for Element {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Element> for ::langue::SyntaxElement {
  fn from(node: Element) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Element {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! element {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Element::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Element`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Primary {
  Group(Group),
  Literal(Literal),
  Reference(Reference),
}

impl Primary {
  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    match node.kind() {
      Group::KIND => Group::cast(node).map(Self::Group),
      Literal::KIND => Literal::cast(node).map(Self::Literal),
      Reference::KIND => Reference::cast(node).map(Self::Reference),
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
      Self::Group(node) => node.syntax(),
      Self::Literal(node) => node.syntax(),
      Self::Reference(node) => node.syntax(),
    }
  }
}

impl ::langue::AstNode for Primary {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Primary> for ::langue::SyntaxElement {
  fn from(node: Primary) -> Self {
    node.syntax().clone().into()
  }
}

impl From<Group> for Primary {
  fn from(node: Group) -> Self {
    Self::Group(node)
  }
}

impl From<Literal> for Primary {
  fn from(node: Literal) -> Self {
    Self::Literal(node)
  }
}

impl From<Reference> for Primary {
  fn from(node: Reference) -> Self {
    Self::Reference(node)
  }
}

impl ::langue::Splice for Primary {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! primary {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Primary::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Primary`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Reference(::langue::SyntaxNode);

impl Reference {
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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(26)))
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

impl ::langue::AstNode for Reference {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Reference> for ::langue::SyntaxElement {
  fn from(node: Reference) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Reference {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! reference {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Reference::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Reference`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Literal(::langue::SyntaxNode);

impl Literal {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(49);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(29)))
  }

  #[must_use]
  pub fn new(
    literal: impl ::langue::Splice,
  ) -> Option<Self> {
    Self::quote(
      "$literal",
      &[
        ("literal", ::langue::Splice::splice(&literal)),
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
pub struct Group(::langue::SyntaxNode);

impl Group {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(50);

  pub fn alternatives(&self) -> impl Iterator<Item = Alternative> {
    self.0.children().filter_map(Alternative::cast)
  }

  #[must_use]
  pub fn build() -> GroupBuilder {
    GroupBuilder {
      alternatives: Vec::new(),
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

#[derive(Clone, Debug)]
pub struct GroupBuilder {
  alternatives: Vec<::std::string::String>,
}

impl GroupBuilder {
  #[must_use]
  pub fn alternatives(mut self, alternatives: impl IntoIterator<Item = impl Into<Alternative>>) -> Self {
    self
      .alternatives
      .extend(alternatives.into_iter().map(|value| ::langue::Splice::splice(&Into::<Alternative>::into(value))));
    self
  }

  #[must_use]
  pub fn finish(self) -> Option<Group> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    words.push("(".into());
    for (index, value) in self.alternatives.into_iter().enumerate() {
      if index > 0 {
        words.push("|".into());
      }

      let name = format!("alternatives{index}");

      words.push(format!("${name}"));

      splices.push((name, value));
    }
    words.push(")".into());

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    Group::quote(&::langue::spaced(&words), &splices)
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
pub struct Annotation(::langue::SyntaxNode);

impl Annotation {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(51);

  #[must_use]
  pub fn annotation(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(27)))
  }

  #[must_use]
  pub fn annotation_call(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(28)))
  }

  pub fn arguments(&self) -> impl Iterator<Item = Argument> {
    self.0.children().filter_map(Argument::cast)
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

impl ::langue::AstNode for Annotation {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Annotation> for ::langue::SyntaxElement {
  fn from(node: Annotation) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Annotation {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! annotation {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Annotation::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Annotation`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Argument(::langue::SyntaxNode);

impl Argument {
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
    let node = language().quote(template, splices, Self::cast)?;

    let text = ::langue::format_node(language(), node.syntax()).ok()?;

    language().quote(&text, &[], Self::cast)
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
