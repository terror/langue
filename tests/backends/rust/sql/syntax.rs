pub mod token {
  pub const SELECT: ::langue::SyntaxKind = ::langue::SyntaxKind(20);
  pub const DISTINCT: ::langue::SyntaxKind = ::langue::SyntaxKind(21);
  pub const FROM: ::langue::SyntaxKind = ::langue::SyntaxKind(22);
  pub const WHERE: ::langue::SyntaxKind = ::langue::SyntaxKind(23);
  pub const JOIN: ::langue::SyntaxKind = ::langue::SyntaxKind(24);
  pub const INNER: ::langue::SyntaxKind = ::langue::SyntaxKind(25);
  pub const LEFT: ::langue::SyntaxKind = ::langue::SyntaxKind(26);
  pub const ON: ::langue::SyntaxKind = ::langue::SyntaxKind(27);
  pub const GROUP: ::langue::SyntaxKind = ::langue::SyntaxKind(28);
  pub const ORDER: ::langue::SyntaxKind = ::langue::SyntaxKind(29);
  pub const BY: ::langue::SyntaxKind = ::langue::SyntaxKind(30);
  pub const HAVING: ::langue::SyntaxKind = ::langue::SyntaxKind(31);
  pub const ASC: ::langue::SyntaxKind = ::langue::SyntaxKind(32);
  pub const DESC: ::langue::SyntaxKind = ::langue::SyntaxKind(33);
  pub const LIMIT: ::langue::SyntaxKind = ::langue::SyntaxKind(34);
  pub const AS: ::langue::SyntaxKind = ::langue::SyntaxKind(35);
  pub const AND: ::langue::SyntaxKind = ::langue::SyntaxKind(36);
  pub const OR: ::langue::SyntaxKind = ::langue::SyntaxKind(37);
  pub const NOT: ::langue::SyntaxKind = ::langue::SyntaxKind(38);
  pub const IS: ::langue::SyntaxKind = ::langue::SyntaxKind(39);
  pub const NULL: ::langue::SyntaxKind = ::langue::SyntaxKind(40);
  pub const NAME: ::langue::SyntaxKind = ::langue::SyntaxKind(41);
  pub const QUOTED: ::langue::SyntaxKind = ::langue::SyntaxKind(42);
  pub const NUMBER: ::langue::SyntaxKind = ::langue::SyntaxKind(43);
  pub const STRING: ::langue::SyntaxKind = ::langue::SyntaxKind(44);
  pub const WHITESPACE: ::langue::SyntaxKind = ::langue::SyntaxKind(45);
  pub const COMMENT: ::langue::SyntaxKind = ::langue::SyntaxKind(46);
}

#[must_use]
pub fn language() -> &'static ::langue::Language {
  static LANGUAGE: ::std::sync::OnceLock<::langue::Language> =
    ::std::sync::OnceLock::new();

  LANGUAGE.get_or_init(|| {
    "grammar sql;\n\ntoken select = /(?i)select/ @highlight(keyword);\ntoken distinct = /(?i)distinct/ @highlight(keyword);\ntoken from = /(?i)from/ @highlight(keyword);\ntoken where = /(?i)where/ @highlight(keyword);\ntoken join = /(?i)join/ @highlight(keyword);\ntoken inner = /(?i)inner/ @highlight(keyword);\ntoken left = /(?i)left/ @highlight(keyword);\ntoken on = /(?i)on/ @highlight(keyword);\ntoken group = /(?i)group/ @highlight(keyword);\ntoken order = /(?i)order/ @highlight(keyword);\ntoken by = /(?i)by/ @highlight(keyword);\ntoken having = /(?i)having/ @highlight(keyword);\ntoken asc = /(?i)asc/ @highlight(keyword);\ntoken desc = /(?i)desc/ @highlight(keyword);\ntoken limit = /(?i)limit/ @highlight(keyword);\ntoken as = /(?i)as/ @highlight(keyword);\ntoken and = /(?i)and/ @highlight(keyword);\ntoken or = /(?i)or/ @highlight(keyword);\ntoken not = /(?i)not/ @highlight(keyword);\ntoken is = /(?i)is/ @highlight(keyword);\ntoken null = /(?i)null/ @highlight(keyword);\ntoken name = /[A-Za-z_][A-Za-z0-9_]*/;\ntoken quoted = /\"([^\"]|\"\")*\"/;\ntoken number = /[0-9]+(\\.[0-9]+)?/ @highlight(number);\ntoken string = /'([^']|'')*'/ @highlight(string);\ntrivia whitespace = /\\s+/;\ntrivia comment = /--[^\\n]*/;\n\nStatements = (Select ';')*;\nSelect =\n  select distinct? columns:Columns\n  from tables:Tables\n  where:Where?\n  group:Group?\n  order:Order?\n  limit:Limit?;\nColumns = '*' | Column (',' Column)*;\nColumn = value:Expr alias:Alias?;\nAlias = as? name:Identifier;\nTables = Table (',' Table)* Join*;\nTable = name:Identifier alias:Alias?;\nJoin = (inner | left)? join table:Table on condition:Expr;\nWhere = where condition:Expr;\nGroup = group by Expr (',' Expr)* Having?;\nHaving = having condition:Expr;\nOrder = order by Ordering (',' Ordering)*;\nOrdering = value:Expr direction:(asc | desc)?;\nLimit = limit count:number;\nIdentifier @inline = name | quoted;\nExpr =\n  | Reference: Identifier ('.' Identifier)?\n  | Number: number\n  | String: string\n  | Null: null\n  | Call: function:name '(' (Expr (',' Expr)* | '*')? ')'\n  | Paren: '(' inner:Expr ')'\n  | Or: lhs:Expr or rhs:Expr @prec(1, left)\n  | And: lhs:Expr and rhs:Expr @prec(2, left)\n  | Not: not operand:Expr @prec(3, prefix)\n  | Is: operand:Expr is not? null @prec(4, postfix)\n  | Compare: lhs:Expr op:('=' | '<>' | '!=' | '<' | '>' | '<=' | '>=') rhs:Expr @prec(4, left)\n  | Add: lhs:Expr op:('+' | '-') rhs:Expr @prec(5, left)\n  | Multiply: lhs:Expr op:('*' | '/' | '%') rhs:Expr @prec(6, left)\n  | Negate: '-' operand:Expr @prec(7, prefix);\n"
      .parse::<::langue::Language>()
      .expect("grammar is valid")
  })
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Statements(::langue::SyntaxNode);

impl Statements {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(47);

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

  pub fn selects(&self) -> impl Iterator<Item = Select> {
    self.0.children().filter_map(Select::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Statements {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Statements> for ::langue::SyntaxElement {
  fn from(node: Statements) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Statements {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! statements {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Statements::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Statements`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Select(::langue::SyntaxNode);

impl Select {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(48);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn columns(&self) -> Option<Columns> {
    self.0.children().find_map(Columns::cast)
  }

  #[must_use]
  pub fn distinct(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(21)))
  }

  #[must_use]
  pub fn from(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(22)))
  }

  #[must_use]
  pub fn group(&self) -> Option<Group> {
    self.0.children().find_map(Group::cast)
  }

  #[must_use]
  pub fn limit(&self) -> Option<Limit> {
    self.0.children().find_map(Limit::cast)
  }

  #[must_use]
  pub fn order(&self) -> Option<Order> {
    self.0.children().find_map(Order::cast)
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
  pub fn select(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(20)))
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }

  #[must_use]
  pub fn tables(&self) -> Option<Tables> {
    self.0.children().find_map(Tables::cast)
  }

  #[must_use]
  pub fn r#where(&self) -> Option<Where> {
    self.0.children().find_map(Where::cast)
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
pub struct Columns(::langue::SyntaxNode);

impl Columns {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(49);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  pub fn columns(&self) -> impl Iterator<Item = Column> {
    self.0.children().filter_map(Column::cast)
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

impl ::langue::AstNode for Columns {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Columns> for ::langue::SyntaxElement {
  fn from(node: Columns) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Columns {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! columns {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Columns::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Columns`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Column(::langue::SyntaxNode);

impl Column {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(50);

  #[must_use]
  pub fn alias(&self) -> Option<Alias> {
    self.0.children().find_map(Alias::cast)
  }

  #[must_use]
  pub fn build(
    value: impl Into<Expr>,
  ) -> ColumnBuilder {
    ColumnBuilder {
      alias: None,
      value: ::langue::Splice::splice(&Into::<Expr>::into(value)),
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
  pub fn value(&self) -> Option<Expr> {
    self.0.children().find_map(Expr::cast)
  }
}

impl ::langue::AstNode for Column {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Column> for ::langue::SyntaxElement {
  fn from(node: Column) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct ColumnBuilder {
  alias: Option<::std::string::String>,
  value: ::std::string::String,
}

impl ColumnBuilder {
  #[must_use]
  pub fn alias(mut self, alias: impl Into<Alias>) -> Self {
    self.alias = Some(::langue::Splice::splice(&Into::<Alias>::into(alias)));
    self
  }

  #[must_use]
  pub fn finish(self) -> Option<Column> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    words.push("$value".into());
    splices.push(("value".into(), self.value));
    if let Some(value) = self.alias {
      words.push("$alias".into());
      splices.push(("alias".into(), value));
    }

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    Column::quote(&::langue::spaced(&words), &splices)
  }
}

impl ::langue::Splice for Column {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Alias(::langue::SyntaxNode);

impl Alias {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(51);

  #[must_use]
  pub fn r#as(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(35)))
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
pub struct Tables(::langue::SyntaxNode);

impl Tables {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(52);

  #[must_use]
  pub fn build() -> TablesBuilder {
    TablesBuilder {
      joins: Vec::new(),
      tables: Vec::new(),
    }
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  pub fn joins(&self) -> impl Iterator<Item = Join> {
    self.0.children().filter_map(Join::cast)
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

  pub fn tables(&self) -> impl Iterator<Item = Table> {
    self.0.children().filter_map(Table::cast)
  }
}

impl ::langue::AstNode for Tables {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Tables> for ::langue::SyntaxElement {
  fn from(node: Tables) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct TablesBuilder {
  joins: Vec<::std::string::String>,
  tables: Vec<::std::string::String>,
}

impl TablesBuilder {
  #[must_use]
  pub fn finish(self) -> Option<Tables> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    for (index, value) in self.tables.into_iter().enumerate() {
      if index > 0 {
        words.push(",".into());
      }

      let name = format!("tables{index}");

      words.push(format!("${name}"));

      splices.push((name, value));
    }
    for (index, value) in self.joins.into_iter().enumerate() {
      let name = format!("joins{index}");

      words.push(format!("${name}"));

      splices.push((name, value));
    }

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    Tables::quote(&::langue::spaced(&words), &splices)
  }

  #[must_use]
  pub fn joins(mut self, joins: impl IntoIterator<Item = impl Into<Join>>) -> Self {
    self
      .joins
      .extend(joins.into_iter().map(|value| ::langue::Splice::splice(&Into::<Join>::into(value))));
    self
  }

  #[must_use]
  pub fn tables(mut self, tables: impl IntoIterator<Item = impl Into<Table>>) -> Self {
    self
      .tables
      .extend(tables.into_iter().map(|value| ::langue::Splice::splice(&Into::<Table>::into(value))));
    self
  }
}

impl ::langue::Splice for Tables {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! tables {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Tables::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Tables`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Table(::langue::SyntaxNode);

impl Table {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(53);

  #[must_use]
  pub fn alias(&self) -> Option<Alias> {
    self.0.children().find_map(Alias::cast)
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
pub struct Join(::langue::SyntaxNode);

impl Join {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(54);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn condition(&self) -> Option<Expr> {
    self.0.children().find_map(Expr::cast)
  }

  #[must_use]
  pub fn inner(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(25)))
  }

  #[must_use]
  pub fn join(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(24)))
  }

  #[must_use]
  pub fn left(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(26)))
  }

  #[must_use]
  pub fn on(&self) -> Option<::langue::SyntaxToken> {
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
    let node = language().quote(template, splices, Self::cast)?;

    let text = ::langue::format_node(language(), node.syntax()).ok()?;

    language().quote(&text, &[], Self::cast)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }

  #[must_use]
  pub fn table(&self) -> Option<Table> {
    self.0.children().find_map(Table::cast)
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
pub struct Where(::langue::SyntaxNode);

impl Where {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(55);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn condition(&self) -> Option<Expr> {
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

  #[must_use]
  pub fn r#where(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(23)))
  }
}

impl ::langue::AstNode for Where {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Where> for ::langue::SyntaxElement {
  fn from(node: Where) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Where {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Group(::langue::SyntaxNode);

impl Group {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(56);

  #[must_use]
  pub fn build(
    group: impl ::langue::Splice,
    by: impl ::langue::Splice,
  ) -> GroupBuilder {
    GroupBuilder {
      by: ::langue::Splice::splice(&by),
      exprs: Vec::new(),
      group: ::langue::Splice::splice(&group),
      having: None,
    }
  }

  #[must_use]
  pub fn by(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(30)))
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  pub fn exprs(&self) -> impl Iterator<Item = Expr> {
    self.0.children().filter_map(Expr::cast)
  }

  #[must_use]
  pub fn group(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(28)))
  }

  #[must_use]
  pub fn having(&self) -> Option<Having> {
    self.0.children().find_map(Having::cast)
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
  by: ::std::string::String,
  exprs: Vec<::std::string::String>,
  group: ::std::string::String,
  having: Option<::std::string::String>,
}

impl GroupBuilder {
  #[must_use]
  pub fn exprs(mut self, exprs: impl IntoIterator<Item = impl Into<Expr>>) -> Self {
    self
      .exprs
      .extend(exprs.into_iter().map(|value| ::langue::Splice::splice(&Into::<Expr>::into(value))));
    self
  }

  #[must_use]
  pub fn finish(self) -> Option<Group> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    words.push("$group".into());
    splices.push(("group".into(), self.group));
    words.push("$by".into());
    splices.push(("by".into(), self.by));
    for (index, value) in self.exprs.into_iter().enumerate() {
      if index > 0 {
        words.push(",".into());
      }

      let name = format!("exprs{index}");

      words.push(format!("${name}"));

      splices.push((name, value));
    }
    if let Some(value) = self.having {
      words.push("$having".into());
      splices.push(("having".into(), value));
    }

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    Group::quote(&::langue::spaced(&words), &splices)
  }

  #[must_use]
  pub fn having(mut self, having: impl Into<Having>) -> Self {
    self.having = Some(::langue::Splice::splice(&Into::<Having>::into(having)));
    self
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
pub struct Having(::langue::SyntaxNode);

impl Having {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(57);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn condition(&self) -> Option<Expr> {
    self.0.children().find_map(Expr::cast)
  }

  #[must_use]
  pub fn having(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(31)))
  }

  #[must_use]
  pub fn new(
    having: impl ::langue::Splice,
    condition: impl Into<Expr>,
  ) -> Option<Self> {
    Self::quote(
      "$having $condition",
      &[
        ("having", ::langue::Splice::splice(&having)),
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

impl ::langue::AstNode for Having {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Having> for ::langue::SyntaxElement {
  fn from(node: Having) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Having {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! having {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Having::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Having`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Order(::langue::SyntaxNode);

impl Order {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(58);

  #[must_use]
  pub fn build(
    order: impl ::langue::Splice,
    by: impl ::langue::Splice,
  ) -> OrderBuilder {
    OrderBuilder {
      by: ::langue::Splice::splice(&by),
      order: ::langue::Splice::splice(&order),
      orderings: Vec::new(),
    }
  }

  #[must_use]
  pub fn by(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(30)))
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn order(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(29)))
  }

  pub fn orderings(&self) -> impl Iterator<Item = Ordering> {
    self.0.children().filter_map(Ordering::cast)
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

impl ::langue::AstNode for Order {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Order> for ::langue::SyntaxElement {
  fn from(node: Order) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct OrderBuilder {
  by: ::std::string::String,
  order: ::std::string::String,
  orderings: Vec<::std::string::String>,
}

impl OrderBuilder {
  #[must_use]
  pub fn finish(self) -> Option<Order> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    words.push("$order".into());
    splices.push(("order".into(), self.order));
    words.push("$by".into());
    splices.push(("by".into(), self.by));
    for (index, value) in self.orderings.into_iter().enumerate() {
      if index > 0 {
        words.push(",".into());
      }

      let name = format!("orderings{index}");

      words.push(format!("${name}"));

      splices.push((name, value));
    }

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    Order::quote(&::langue::spaced(&words), &splices)
  }

  #[must_use]
  pub fn orderings(mut self, orderings: impl IntoIterator<Item = impl Into<Ordering>>) -> Self {
    self
      .orderings
      .extend(orderings.into_iter().map(|value| ::langue::Splice::splice(&Into::<Ordering>::into(value))));
    self
  }
}

impl ::langue::Splice for Order {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! order {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Order::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Order`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Ordering(::langue::SyntaxNode);

impl Ordering {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(59);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn direction(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(32..=33)))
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

impl ::langue::AstNode for Ordering {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Ordering> for ::langue::SyntaxElement {
  fn from(node: Ordering) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Ordering {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! ordering {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Ordering::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Ordering`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Limit(::langue::SyntaxNode);

impl Limit {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(60);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn count(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(43)))
  }

  #[must_use]
  pub fn limit(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(34)))
  }

  #[must_use]
  pub fn new(
    limit: impl ::langue::Splice,
    count: impl ::langue::Splice,
  ) -> Option<Self> {
    Self::quote(
      "$limit $count",
      &[
        ("limit", ::langue::Splice::splice(&limit)),
        ("count", ::langue::Splice::splice(&count)),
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

impl ::langue::AstNode for Limit {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Limit> for ::langue::SyntaxElement {
  fn from(node: Limit) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Limit {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! limit {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Limit::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Limit`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Expr {
  Add(Add),
  And(And),
  Call(Call),
  Compare(Compare),
  Is(Is),
  Multiply(Multiply),
  Negate(Negate),
  Not(Not),
  Null(Null),
  Number(Number),
  Or(Or),
  Paren(Paren),
  Reference(Reference),
  String(String),
}

impl Expr {
  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    match node.kind() {
      Add::KIND => Add::cast(node).map(Self::Add),
      And::KIND => And::cast(node).map(Self::And),
      Call::KIND => Call::cast(node).map(Self::Call),
      Compare::KIND => Compare::cast(node).map(Self::Compare),
      Is::KIND => Is::cast(node).map(Self::Is),
      Multiply::KIND => Multiply::cast(node).map(Self::Multiply),
      Negate::KIND => Negate::cast(node).map(Self::Negate),
      Not::KIND => Not::cast(node).map(Self::Not),
      Null::KIND => Null::cast(node).map(Self::Null),
      Number::KIND => Number::cast(node).map(Self::Number),
      Or::KIND => Or::cast(node).map(Self::Or),
      Paren::KIND => Paren::cast(node).map(Self::Paren),
      Reference::KIND => Reference::cast(node).map(Self::Reference),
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
      Self::Add(node) => node.syntax(),
      Self::And(node) => node.syntax(),
      Self::Call(node) => node.syntax(),
      Self::Compare(node) => node.syntax(),
      Self::Is(node) => node.syntax(),
      Self::Multiply(node) => node.syntax(),
      Self::Negate(node) => node.syntax(),
      Self::Not(node) => node.syntax(),
      Self::Null(node) => node.syntax(),
      Self::Number(node) => node.syntax(),
      Self::Or(node) => node.syntax(),
      Self::Paren(node) => node.syntax(),
      Self::Reference(node) => node.syntax(),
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

impl From<Add> for Expr {
  fn from(node: Add) -> Self {
    Self::Add(node)
  }
}

impl From<And> for Expr {
  fn from(node: And) -> Self {
    Self::And(node)
  }
}

impl From<Call> for Expr {
  fn from(node: Call) -> Self {
    Self::Call(node)
  }
}

impl From<Compare> for Expr {
  fn from(node: Compare) -> Self {
    Self::Compare(node)
  }
}

impl From<Is> for Expr {
  fn from(node: Is) -> Self {
    Self::Is(node)
  }
}

impl From<Multiply> for Expr {
  fn from(node: Multiply) -> Self {
    Self::Multiply(node)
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

impl From<Null> for Expr {
  fn from(node: Null) -> Self {
    Self::Null(node)
  }
}

impl From<Number> for Expr {
  fn from(node: Number) -> Self {
    Self::Number(node)
  }
}

impl From<Or> for Expr {
  fn from(node: Or) -> Self {
    Self::Or(node)
  }
}

impl From<Paren> for Expr {
  fn from(node: Paren) -> Self {
    Self::Paren(node)
  }
}

impl From<Reference> for Expr {
  fn from(node: Reference) -> Self {
    Self::Reference(node)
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
pub struct Reference(::langue::SyntaxNode);

impl Reference {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(63);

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
pub struct Number(::langue::SyntaxNode);

impl Number {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(64);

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
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(65);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(44)))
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
pub struct Null(::langue::SyntaxNode);

impl Null {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(66);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn new(
    null: impl ::langue::Splice,
  ) -> Option<Self> {
    Self::quote(
      "$null",
      &[
        ("null", ::langue::Splice::splice(&null)),
      ],
    )
  }

  #[must_use]
  pub fn null(&self) -> Option<::langue::SyntaxToken> {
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
pub struct Call(::langue::SyntaxNode);

impl Call {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(67);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  pub fn exprs(&self) -> impl Iterator<Item = Expr> {
    self.0.children().filter_map(Expr::cast)
  }

  #[must_use]
  pub fn function(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(41)))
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
pub struct Paren(::langue::SyntaxNode);

impl Paren {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(68);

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
pub struct Or(::langue::SyntaxNode);

impl Or {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(69);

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
    or: impl ::langue::Splice,
    rhs: impl Into<Expr>,
  ) -> Option<Self> {
    Self::quote(
      "$lhs $or $rhs",
      &[
        ("lhs", ::langue::Splice::splice(&Into::<Expr>::into(lhs))),
        ("or", ::langue::Splice::splice(&or)),
        ("rhs", ::langue::Splice::splice(&Into::<Expr>::into(rhs))),
      ],
    )
  }

  #[must_use]
  pub fn or(&self) -> Option<::langue::SyntaxToken> {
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
  pub fn rhs(&self) -> Option<Expr> {
    self.0.children().filter_map(Expr::cast).nth(1)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for Or {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Or> for ::langue::SyntaxElement {
  fn from(node: Or) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Or {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! or {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Or::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Or`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct And(::langue::SyntaxNode);

impl And {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(70);

  #[must_use]
  pub fn and(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(36)))
  }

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
    and: impl ::langue::Splice,
    rhs: impl Into<Expr>,
  ) -> Option<Self> {
    Self::quote(
      "$lhs $and $rhs",
      &[
        ("lhs", ::langue::Splice::splice(&Into::<Expr>::into(lhs))),
        ("and", ::langue::Splice::splice(&and)),
        ("rhs", ::langue::Splice::splice(&Into::<Expr>::into(rhs))),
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
  pub fn rhs(&self) -> Option<Expr> {
    self.0.children().filter_map(Expr::cast).nth(1)
  }

  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
}

impl ::langue::AstNode for And {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<And> for ::langue::SyntaxElement {
  fn from(node: And) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for And {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! and {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    And::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `And`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Not(::langue::SyntaxNode);

impl Not {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(71);

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn new(
    not: impl ::langue::Splice,
    operand: impl Into<Expr>,
  ) -> Option<Self> {
    Self::quote(
      "$not $operand",
      &[
        ("not", ::langue::Splice::splice(&not)),
        ("operand", ::langue::Splice::splice(&Into::<Expr>::into(operand))),
      ],
    )
  }

  #[must_use]
  pub fn not(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(38)))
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
pub struct Is(::langue::SyntaxNode);

impl Is {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(72);

  #[must_use]
  pub fn build(
    operand: impl Into<Expr>,
    is: impl ::langue::Splice,
    null: impl ::langue::Splice,
  ) -> IsBuilder {
    IsBuilder {
      is: ::langue::Splice::splice(&is),
      not: None,
      null: ::langue::Splice::splice(&null),
      operand: ::langue::Splice::splice(&Into::<Expr>::into(operand)),
    }
  }

  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }

  #[must_use]
  pub fn is(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(39)))
  }

  #[must_use]
  pub fn not(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(38)))
  }

  #[must_use]
  pub fn null(&self) -> Option<::langue::SyntaxToken> {
    self
      .0
      .children_with_tokens()
      .filter_map(::langue::SyntaxElement::into_token)
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(40)))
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

impl ::langue::AstNode for Is {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Is> for ::langue::SyntaxElement {
  fn from(node: Is) -> Self {
    node.syntax().clone().into()
  }
}

#[derive(Clone, Debug)]
pub struct IsBuilder {
  is: ::std::string::String,
  not: Option<::std::string::String>,
  null: ::std::string::String,
  operand: ::std::string::String,
}

impl IsBuilder {
  #[must_use]
  pub fn finish(self) -> Option<Is> {
    let mut words = Vec::<::std::string::String>::new();

    let mut splices =
      Vec::<(::std::string::String, ::std::string::String)>::new();

    words.push("$operand".into());
    splices.push(("operand".into(), self.operand));
    words.push("$is".into());
    splices.push(("is".into(), self.is));
    if let Some(value) = self.not {
      words.push("$not".into());
      splices.push(("not".into(), value));
    }
    words.push("$null".into());
    splices.push(("null".into(), self.null));

    let splices = splices
      .iter()
      .map(|(name, value)| (name.as_str(), value.clone()))
      .collect::<Vec<(&str, ::std::string::String)>>();

    Is::quote(&::langue::spaced(&words), &splices)
  }

  #[must_use]
  pub fn not(mut self, not: impl ::langue::Splice) -> Self {
    self.not = Some(::langue::Splice::splice(&not));
    self
  }
}

impl ::langue::Splice for Is {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! is {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Is::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Is`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Compare(::langue::SyntaxNode);

impl Compare {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(73);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(9..=15)))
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

impl ::langue::AstNode for Compare {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Compare> for ::langue::SyntaxElement {
  fn from(node: Compare) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Compare {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! compare {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Compare::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Compare`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Add(::langue::SyntaxNode);

impl Add {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(74);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(16..=17)))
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

impl ::langue::AstNode for Add {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Add> for ::langue::SyntaxElement {
  fn from(node: Add) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Add {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! add {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Add::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Add`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Multiply(::langue::SyntaxNode);

impl Multiply {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(75);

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
      .find(|token| matches!(token.kind(), ::langue::SyntaxKind(4 | 18..=19)))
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

impl ::langue::AstNode for Multiply {
  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    Self::cast(node)
  }

  fn syntax(&self) -> &::langue::SyntaxNode {
    self.syntax()
  }
}

impl From<Multiply> for ::langue::SyntaxElement {
  fn from(node: Multiply) -> Self {
    node.syntax().clone().into()
  }
}

impl ::langue::Splice for Multiply {
  fn splice(&self) -> ::std::string::String {
    self.syntax().to_string()
  }
}

#[allow(unused_macros)]
macro_rules! multiply {
  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {
    Multiply::quote(
      $template,
      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],
    )
    .expect(concat!("`", $template, "` does not parse as `Multiply`"))
  };
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Negate(::langue::SyntaxNode);

impl Negate {
  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(76);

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
