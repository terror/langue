pub const REBUILT: &[::langue::SyntaxKind] = &[
  Alternative::KIND,
  File::KIND,
  Group::KIND,
  Header::KIND,
  Import::KIND,
  Indent::KIND,
  Kind::KIND,
  Language::KIND,
  Layout::KIND,
  Literal::KIND,
  Mode::KIND,
  Reference::KIND,
  Rule::KIND,
];

pub fn children(node: ::langue::SyntaxNode) -> Option<Vec<::langue::SyntaxElement>> {
  match node.kind() {
    Alternative::KIND => {
      let node = Alternative::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.elements().map(Into::into));

      Some(elements)
    }
    Annotation::KIND => {
      let node = Annotation::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.annotation().map(Into::into));
      elements.extend(node.annotation_call().map(Into::into));
      elements.extend(node.arguments().map(Into::into));

      Some(elements)
    }
    Element::KIND => {
      let node = Element::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.annotations().map(Into::into));
      elements.extend(node.item().map(Into::into));
      elements.extend(node.names().map(Into::into));
      elements.extend(node.operator().map(Into::into));

      Some(elements)
    }
    File::KIND => {
      let node = File::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.header().map(Into::into));
      elements.extend(node.items().map(Into::into));

      Some(elements)
    }
    Group::KIND => {
      let node = Group::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.alternatives().map(Into::into));

      Some(elements)
    }
    Header::KIND => {
      let node = Header::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.name().map(Into::into));

      Some(elements)
    }
    Import::KIND => {
      let node = Import::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.path().map(Into::into));

      Some(elements)
    }
    Indent::KIND => {
      let node = Indent::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.width().map(Into::into));

      Some(elements)
    }
    Kind::KIND => {
      let node = Kind::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.annotations().map(Into::into));
      elements.extend(node.name().map(Into::into));
      elements.extend(node.visibility().map(Into::into));

      Some(elements)
    }
    Language::KIND => {
      let node = Language::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.name().map(Into::into));
      elements.extend(node.path().map(Into::into));

      Some(elements)
    }
    Layout::KIND => {
      let node = Layout::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.layout().map(Into::into));
      elements.extend(node.name().map(Into::into));

      Some(elements)
    }
    Literal::KIND => {
      let node = Literal::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.literal().map(Into::into));

      Some(elements)
    }
    Mode::KIND => {
      let node = Mode::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.annotations().map(Into::into));
      elements.extend(node.name().map(Into::into));

      Some(elements)
    }
    Reference::KIND => {
      let node = Reference::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.name().map(Into::into));

      Some(elements)
    }
    Rule::KIND => {
      let node = Rule::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.alternatives().map(Into::into));
      elements.extend(node.annotations().map(Into::into));
      elements.extend(node.name().map(Into::into));

      Some(elements)
    }
    Token::KIND => {
      let node = Token::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.annotations().map(Into::into));
      elements.extend(node.name().map(Into::into));
      elements.extend(node.regex().map(Into::into));

      Some(elements)
    }
    Argument::KIND => Some(Vec::new()),
    _ => None,
  }
}

pub fn rebuild(node: ::langue::SyntaxNode) -> Option<::langue::SyntaxNode> {
  match node.kind() {
    Alternative::KIND => {
      let node = Alternative::cast(node)?;

      let builder = Alternative::build();

      let builder = builder.elements(node.elements());

      builder.finish().map(|node| node.syntax().clone())
    }
    File::KIND => {
      let node = File::cast(node)?;

      let builder = File::build();

      let builder = match node.header() {
        Some(value) => builder.header(value),
        None => builder,
      };

      let builder = builder.items(node.items());

      builder.finish().map(|node| node.syntax().clone())
    }
    Group::KIND => {
      let node = Group::cast(node)?;

      let builder = Group::build();

      let builder = builder.alternatives(node.alternatives());

      builder.finish().map(|node| node.syntax().clone())
    }
    Header::KIND => {
      let node = Header::cast(node)?;

      Header::new(node.name()?).map(|node| node.syntax().clone())
    }
    Import::KIND => {
      let node = Import::cast(node)?;

      Import::new(node.path()?).map(|node| node.syntax().clone())
    }
    Indent::KIND => {
      let node = Indent::cast(node)?;

      Indent::new(node.width()?).map(|node| node.syntax().clone())
    }
    Kind::KIND => {
      let node = Kind::cast(node)?;

      let builder = Kind::build(node.name()?, node.visibility()?);

      let builder = builder.annotations(node.annotations());

      builder.finish().map(|node| node.syntax().clone())
    }
    Language::KIND => {
      let node = Language::cast(node)?;

      Language::new(node.name()?, node.path()?).map(|node| node.syntax().clone())
    }
    Layout::KIND => {
      let node = Layout::cast(node)?;

      Layout::new(node.name()?, node.layout()?).map(|node| node.syntax().clone())
    }
    Literal::KIND => {
      let node = Literal::cast(node)?;

      Literal::new(node.literal()?).map(|node| node.syntax().clone())
    }
    Mode::KIND => {
      let node = Mode::cast(node)?;

      let builder = Mode::build(node.name()?);

      let builder = builder.annotations(node.annotations());

      builder.finish().map(|node| node.syntax().clone())
    }
    Reference::KIND => {
      let node = Reference::cast(node)?;

      Reference::new(node.name()?).map(|node| node.syntax().clone())
    }
    Rule::KIND => {
      let node = Rule::cast(node)?;

      let builder = Rule::build(node.name()?);

      let builder = builder.alternatives(node.alternatives());

      let builder = builder.annotations(node.annotations());

      builder.finish().map(|node| node.syntax().clone())
    }
    _ => None,
  }
}
