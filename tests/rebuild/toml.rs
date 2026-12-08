pub const REBUILT: &[::langue::SyntaxKind] = &[
  ArrayTable::KIND,
  Document::KIND,
  False::KIND,
  Float::KIND,
  InlineTable::KIND,
  Integer::KIND,
  Pair::KIND,
  Table::KIND,
  True::KIND,
];

pub fn children(node: ::langue::SyntaxNode) -> Option<Vec<::langue::SyntaxElement>> {
  match node.kind() {
    Array::KIND => {
      let node = Array::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.values().map(Into::into));

      Some(elements)
    }
    ArrayTable::KIND => {
      let node = ArrayTable::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.key().map(Into::into));

      Some(elements)
    }
    DateTime::KIND => {
      let node = DateTime::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.datetime().map(Into::into));
      elements.extend(node.time().map(Into::into));

      Some(elements)
    }
    Document::KIND => {
      let node = Document::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.items().map(Into::into));

      Some(elements)
    }
    Float::KIND => {
      let node = Float::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.float().map(Into::into));

      Some(elements)
    }
    InlineTable::KIND => {
      let node = InlineTable::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.pairs().map(Into::into));

      Some(elements)
    }
    Integer::KIND => {
      let node = Integer::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.integer().map(Into::into));

      Some(elements)
    }
    Pair::KIND => {
      let node = Pair::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.key().map(Into::into));
      elements.extend(node.value().map(Into::into));

      Some(elements)
    }
    String::KIND => {
      let node = String::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.literal().map(Into::into));
      elements.extend(node.multiline().map(Into::into));
      elements.extend(node.multiline_literal().map(Into::into));
      elements.extend(node.string().map(Into::into));

      Some(elements)
    }
    Table::KIND => {
      let node = Table::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.key().map(Into::into));

      Some(elements)
    }
    False::KIND | Key::KIND | True::KIND => Some(Vec::new()),
    _ => None,
  }
}

pub fn rebuild(node: ::langue::SyntaxNode) -> Option<::langue::SyntaxNode> {
  match node.kind() {
    ArrayTable::KIND => {
      let node = ArrayTable::cast(node)?;

      ArrayTable::new(node.key()?).map(|node| node.syntax().clone())
    }
    Document::KIND => {
      let node = Document::cast(node)?;

      let builder = Document::build();

      let builder = builder.items(node.items());

      builder.finish().map(|node| node.syntax().clone())
    }
    False::KIND => False::new().map(|node| node.syntax().clone()),
    Float::KIND => {
      let node = Float::cast(node)?;

      Float::new(node.float()?).map(|node| node.syntax().clone())
    }
    InlineTable::KIND => {
      let node = InlineTable::cast(node)?;

      let builder = InlineTable::build();

      let builder = builder.pairs(node.pairs());

      builder.finish().map(|node| node.syntax().clone())
    }
    Integer::KIND => {
      let node = Integer::cast(node)?;

      Integer::new(node.integer()?).map(|node| node.syntax().clone())
    }
    Pair::KIND => {
      let node = Pair::cast(node)?;

      Pair::new(node.key()?, node.value()?).map(|node| node.syntax().clone())
    }
    Table::KIND => {
      let node = Table::cast(node)?;

      Table::new(node.key()?).map(|node| node.syntax().clone())
    }
    True::KIND => True::new().map(|node| node.syntax().clone()),
    _ => None,
  }
}
