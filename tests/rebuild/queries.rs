pub const REBUILT: &[::langue::SyntaxKind] = &[
  File::KIND,
  Query::KIND,
  Sql::KIND,
];

pub fn children(node: ::langue::SyntaxNode) -> Option<Vec<::langue::SyntaxElement>> {
  match node.kind() {
    File::KIND => {
      let node = File::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.queries().map(Into::into));

      Some(elements)
    }
    Query::KIND => {
      let node = Query::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.body().map(Into::into));
      elements.extend(node.name().map(Into::into));

      Some(elements)
    }
    Sql::KIND => {
      let node = Sql::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.close().map(Into::into));
      elements.extend(node.open().map(Into::into));
      elements.extend(node.text().map(Into::into));

      Some(elements)
    }
    _ => None,
  }
}

pub fn rebuild(node: ::langue::SyntaxNode) -> Option<::langue::SyntaxNode> {
  match node.kind() {
    File::KIND => {
      let node = File::cast(node)?;

      let builder = File::build();

      let builder = builder.queries(node.queries());

      builder.finish().map(|node| node.syntax().clone())
    }
    Query::KIND => {
      let node = Query::cast(node)?;

      Query::new(node.name()?, node.body()?).map(|node| node.syntax().clone())
    }
    Sql::KIND => {
      let node = Sql::cast(node)?;

      let builder = Sql::build(node.open()?, node.close()?);

      let builder = match node.text() {
        Some(value) => builder.text(value),
        None => builder,
      };

      builder.finish().map(|node| node.syntax().clone())
    }
    _ => None,
  }
}
