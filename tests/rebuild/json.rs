pub const REBUILT: &[::langue::SyntaxKind] = &[
  Array::KIND,
  ElementList::KIND,
  False::KIND,
  Member::KIND,
  MemberList::KIND,
  Null::KIND,
  Number::KIND,
  Object::KIND,
  String::KIND,
  True::KIND,
];

pub fn children(node: ::langue::SyntaxNode) -> Option<Vec<::langue::SyntaxElement>> {
  match node.kind() {
    Array::KIND => {
      let node = Array::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.elements().map(Into::into));

      Some(elements)
    }
    ElementList::KIND => {
      let node = ElementList::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.values().map(Into::into));

      Some(elements)
    }
    Member::KIND => {
      let node = Member::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.key().map(Into::into));
      elements.extend(node.value().map(Into::into));

      Some(elements)
    }
    MemberList::KIND => {
      let node = MemberList::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.members().map(Into::into));

      Some(elements)
    }
    Number::KIND => {
      let node = Number::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.number().map(Into::into));

      Some(elements)
    }
    Object::KIND => {
      let node = Object::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.members().map(Into::into));

      Some(elements)
    }
    String::KIND => {
      let node = String::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.string().map(Into::into));

      Some(elements)
    }
    False::KIND | Null::KIND | True::KIND => Some(Vec::new()),
    _ => None,
  }
}

pub fn rebuild(node: ::langue::SyntaxNode) -> Option<::langue::SyntaxNode> {
  match node.kind() {
    Array::KIND => {
      let node = Array::cast(node)?;

      let builder = Array::build();

      let builder = match node.elements() {
        Some(value) => builder.elements(value),
        None => builder,
      };

      builder.finish().map(|node| node.syntax().clone())
    }
    ElementList::KIND => {
      let node = ElementList::cast(node)?;

      let builder = ElementList::build();

      let builder = builder.values(node.values());

      builder.finish().map(|node| node.syntax().clone())
    }
    False::KIND => False::new().map(|node| node.syntax().clone()),
    Member::KIND => {
      let node = Member::cast(node)?;

      Member::new(node.key()?, node.value()?).map(|node| node.syntax().clone())
    }
    MemberList::KIND => {
      let node = MemberList::cast(node)?;

      let builder = MemberList::build();

      let builder = builder.members(node.members());

      builder.finish().map(|node| node.syntax().clone())
    }
    Null::KIND => Null::new().map(|node| node.syntax().clone()),
    Number::KIND => {
      let node = Number::cast(node)?;

      Number::new(node.number()?).map(|node| node.syntax().clone())
    }
    Object::KIND => {
      let node = Object::cast(node)?;

      let builder = Object::build();

      let builder = match node.members() {
        Some(value) => builder.members(value),
        None => builder,
      };

      builder.finish().map(|node| node.syntax().clone())
    }
    String::KIND => {
      let node = String::cast(node)?;

      String::new(node.string()?).map(|node| node.syntax().clone())
    }
    True::KIND => True::new().map(|node| node.syntax().clone()),
    _ => None,
  }
}
