pub mod token {
  pub const NAME: ::langue::SyntaxKind = ::langue::SyntaxKind(6);
  pub const OPEN: ::langue::SyntaxKind = ::langue::SyntaxKind(7);
  pub const CLOSE: ::langue::SyntaxKind = ::langue::SyntaxKind(8);
  pub const TEXT: ::langue::SyntaxKind = ::langue::SyntaxKind(9);
  pub const WHITESPACE: ::langue::SyntaxKind = ::langue::SyntaxKind(10);
  pub const COMMENT: ::langue::SyntaxKind = ::langue::SyntaxKind(11);
}

#[must_use]
pub fn language() -> &'static ::langue::Language {
  static LANGUAGE: ::std::sync::OnceLock<::langue::Language> =
    ::std::sync::OnceLock::new();

  LANGUAGE.get_or_init(|| {
    "grammar queries;\n\nmode sql @inject(sql);\n\nkind query: hoisted;\n\ntoken name = /[a-z_][a-z0-9_]*/;\ntoken open = /`/ @push(sql) @highlight(string);\ntoken close = /`/ @mode(sql) @pop @highlight(string);\ntoken text = /[^`]+/ @mode(sql);\ntrivia whitespace = /\\s+/;\ntrivia comment = /#[^\\n]*/ @highlight(comment);\n\nFile = Query*;\n\nQuery = 'query' name:name @def(query) '=' body:Sql ';';\n\nSql = open text? close;\n"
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
      queries: Vec::new(),
    }
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  pub fn queries(&self) -> impl Iterator<Item = Query> {
    self.0.children().filter_map(Query::cast)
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
  queries: Vec<::std::string::String>,
}

impl FileBuilder {
  #[must_use]
  pub fn finish(self) -> Option<File> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    for (index, value) in self.queries.into_iter().enumerate() {
      let name = format!("queries{index}");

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
  pub fn queries(mut self, queries: impl IntoIterator<Item = impl Into<Query>>) -> Self {
    self
      .queries
      .extend(queries.into_iter().map(|value| ::langue::Splice::splice(&Into::<Query>::into(value))));
    self
  }
}

impl ::langue::Splice for File {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Query(::langue::SyntaxNode);

impl Query {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(13);

  #[must_use]
  pub fn body(&self) -> Option<Sql> {
    self.0.children().find_map(Sql::cast)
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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(6)))
  }

  #[must_use]
  pub fn new(
    name: impl ::langue::Splice,
    body: impl Into<Sql>,
  ) -> Option<Self> {
    Self::quote(
      "query $name = $body;",
      &[
        ("name", ::langue::Splice::splice(&name)),
        ("body", ::langue::Splice::splice(&Into::<Sql>::into(body))),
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

impl ::langue::AstNode for Query {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Query> for ::langue::SyntaxElement {
  fn from(node: Query) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Query {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! query {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Query::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Query`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Sql(::langue::SyntaxNode);

impl Sql {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(14);

  #[must_use]
  pub fn build(
    open: impl ::langue::Splice,
    close: impl ::langue::Splice,
  ) -> SqlBuilder {
    SqlBuilder {
      close: ::langue::Splice::splice(&close),
      open: ::langue::Splice::splice(&open),
      text: None,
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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(8)))
  }

  #[must_use]
  pub fn open(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(7)))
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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(9)))
  }
}

impl ::langue::AstNode for Sql {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Sql> for ::langue::SyntaxElement {
  fn from(node: Sql) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct SqlBuilder {
  close: ::std::string::String,
  open: ::std::string::String,
  text: Option<::std::string::String>,
}

impl SqlBuilder {
  #[must_use]
  pub fn finish(self) -> Option<Sql> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    words.push("$open".into());
    splices.push(("open".into(), self.open));
    if let Some(value) = self.text {
      words.push("$text".into());
      splices.push(("text".into(), value));
    }
    words.push("$close".into());
    splices.push(("close".into(), self.close));

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    Sql::quote(&::langue::spaced(&words), &splices)
  }

  #[must_use]
  pub fn text(mut self, text: impl ::langue::Splice) -> Self {
    self.text = Some(::langue::Splice::splice(&text));
    self
  }
}

impl ::langue::Splice for Sql {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! sql {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Sql::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Sql`"))
  };
}
