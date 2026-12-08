pub const REBUILT: &[::langue::SyntaxKind] = &[
  File::KIND,
  Property::KIND,
  Section::KIND,
];

pub fn children(node: ::langue::SyntaxNode) -> Option<Vec<::langue::SyntaxElement>> {
  match node.kind() {
    File::KIND => {
      let node = File::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.items().map(Into::into));

      Some(elements)
    }
    Property::KIND => {
      let node = Property::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.end().map(Into::into));
      elements.extend(node.equals().map(Into::into));
      elements.extend(node.key().map(Into::into));
      elements.extend(node.value().map(Into::into));

      Some(elements)
    }
    Section::KIND => {
      let node = Section::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.name().map(Into::into));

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

      let builder = builder.items(node.items());

      builder.finish().map(|node| node.syntax().clone())
    }
    Property::KIND => {
      let node = Property::cast(node)?;

      let builder = Property::build(node.key()?, node.equals()?);

      let builder = match node.end() {
        Some(value) => builder.end(value),
        None => builder,
      };

      let builder = match node.value() {
        Some(value) => builder.value(value),
        None => builder,
      };

      builder.finish().map(|node| node.syntax().clone())
    }
    Section::KIND => {
      let node = Section::cast(node)?;

      Section::new(node.name()?).map(|node| node.syntax().clone())
    }
    _ => None,
  }
}
