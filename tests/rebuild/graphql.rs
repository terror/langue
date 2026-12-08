pub const REBUILT: &[::langue::SyntaxKind] = &[
  Arguments::KIND,
  Document::KIND,
  Enum::KIND,
  EnumValue::KIND,
  False::KIND,
  Implements::KIND,
  Input::KIND,
  Interface::KIND,
  List::KIND,
  ListType::KIND,
  NamedType::KIND,
  Null::KIND,
  Number::KIND,
  Object::KIND,
  ObjectField::KIND,
  ObjectValue::KIND,
  Scalar::KIND,
  Schema::KIND,
  String::KIND,
  True::KIND,
  Union::KIND,
  UnionMembers::KIND,
];

pub fn children(node: ::langue::SyntaxNode) -> Option<Vec<::langue::SyntaxElement>> {
  match node.kind() {
    Arguments::KIND => {
      let node = Arguments::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.input_values().map(Into::into));

      Some(elements)
    }
    Document::KIND => {
      let node = Document::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.definitions().map(Into::into));

      Some(elements)
    }
    Enum::KIND => {
      let node = Enum::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.name().map(Into::into));
      elements.extend(node.values().map(Into::into));

      Some(elements)
    }
    EnumValue::KIND => {
      let node = EnumValue::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.name().map(Into::into));

      Some(elements)
    }
    FieldDefinition::KIND => {
      let node = FieldDefinition::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.arguments().map(Into::into));
      elements.extend(node.name().map(Into::into));
      elements.extend(node.r#type().map(Into::into));

      Some(elements)
    }
    Implements::KIND => {
      let node = Implements::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.names().map(Into::into));

      Some(elements)
    }
    Input::KIND => {
      let node = Input::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.fields().map(Into::into));
      elements.extend(node.name().map(Into::into));

      Some(elements)
    }
    InputValue::KIND => {
      let node = InputValue::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.default().map(Into::into));
      elements.extend(node.name().map(Into::into));
      elements.extend(node.r#type().map(Into::into));

      Some(elements)
    }
    Interface::KIND => {
      let node = Interface::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.fields().map(Into::into));
      elements.extend(node.interfaces().map(Into::into));
      elements.extend(node.name().map(Into::into));

      Some(elements)
    }
    List::KIND => {
      let node = List::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.values().map(Into::into));

      Some(elements)
    }
    ListType::KIND => {
      let node = ListType::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.item().map(Into::into));

      Some(elements)
    }
    NamedType::KIND => {
      let node = NamedType::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.name().map(Into::into));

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

      elements.extend(node.fields().map(Into::into));
      elements.extend(node.interfaces().map(Into::into));
      elements.extend(node.name().map(Into::into));

      Some(elements)
    }
    ObjectField::KIND => {
      let node = ObjectField::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.name().map(Into::into));
      elements.extend(node.value().map(Into::into));

      Some(elements)
    }
    ObjectValue::KIND => {
      let node = ObjectValue::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.object_fields().map(Into::into));

      Some(elements)
    }
    OperationType::KIND => {
      let node = OperationType::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.operation().map(Into::into));
      elements.extend(node.r#type().map(Into::into));

      Some(elements)
    }
    Scalar::KIND => {
      let node = Scalar::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.name().map(Into::into));

      Some(elements)
    }
    Schema::KIND => {
      let node = Schema::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.operations().map(Into::into));

      Some(elements)
    }
    String::KIND => {
      let node = String::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.string().map(Into::into));

      Some(elements)
    }
    Union::KIND => {
      let node = Union::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.members().map(Into::into));
      elements.extend(node.name().map(Into::into));

      Some(elements)
    }
    UnionMembers::KIND => {
      let node = UnionMembers::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.names().map(Into::into));

      Some(elements)
    }
    False::KIND | Null::KIND | True::KIND => Some(Vec::new()),
    _ => None,
  }
}

pub fn rebuild(node: ::langue::SyntaxNode) -> Option<::langue::SyntaxNode> {
  match node.kind() {
    Arguments::KIND => {
      let node = Arguments::cast(node)?;

      let builder = Arguments::build();

      let builder = builder.input_values(node.input_values());

      builder.finish().map(|node| node.syntax().clone())
    }
    Document::KIND => {
      let node = Document::cast(node)?;

      let builder = Document::build();

      let builder = builder.definitions(node.definitions());

      builder.finish().map(|node| node.syntax().clone())
    }
    Enum::KIND => {
      let node = Enum::cast(node)?;

      let builder = Enum::build(node.name()?);

      let builder = builder.values(node.values());

      builder.finish().map(|node| node.syntax().clone())
    }
    EnumValue::KIND => {
      let node = EnumValue::cast(node)?;

      EnumValue::new(node.name()?).map(|node| node.syntax().clone())
    }
    False::KIND => False::new().map(|node| node.syntax().clone()),
    Implements::KIND => {
      let node = Implements::cast(node)?;

      let builder = Implements::build();

      let builder = builder.names(node.names());

      builder.finish().map(|node| node.syntax().clone())
    }
    Input::KIND => {
      let node = Input::cast(node)?;

      let builder = Input::build(node.name()?);

      let builder = builder.fields(node.fields());

      builder.finish().map(|node| node.syntax().clone())
    }
    Interface::KIND => {
      let node = Interface::cast(node)?;

      let builder = Interface::build(node.name()?);

      let builder = builder.fields(node.fields());

      let builder = match node.interfaces() {
        Some(value) => builder.interfaces(value),
        None => builder,
      };

      builder.finish().map(|node| node.syntax().clone())
    }
    List::KIND => {
      let node = List::cast(node)?;

      let builder = List::build();

      let builder = builder.values(node.values());

      builder.finish().map(|node| node.syntax().clone())
    }
    ListType::KIND => {
      let node = ListType::cast(node)?;

      ListType::new(node.item()?).map(|node| node.syntax().clone())
    }
    NamedType::KIND => {
      let node = NamedType::cast(node)?;

      NamedType::new(node.name()?).map(|node| node.syntax().clone())
    }
    Null::KIND => Null::new().map(|node| node.syntax().clone()),
    Number::KIND => {
      let node = Number::cast(node)?;

      Number::new(node.number()?).map(|node| node.syntax().clone())
    }
    Object::KIND => {
      let node = Object::cast(node)?;

      let builder = Object::build(node.name()?);

      let builder = builder.fields(node.fields());

      let builder = match node.interfaces() {
        Some(value) => builder.interfaces(value),
        None => builder,
      };

      builder.finish().map(|node| node.syntax().clone())
    }
    ObjectField::KIND => {
      let node = ObjectField::cast(node)?;

      ObjectField::new(node.name()?, node.value()?).map(|node| node.syntax().clone())
    }
    ObjectValue::KIND => {
      let node = ObjectValue::cast(node)?;

      let builder = ObjectValue::build();

      let builder = builder.object_fields(node.object_fields());

      builder.finish().map(|node| node.syntax().clone())
    }
    Scalar::KIND => {
      let node = Scalar::cast(node)?;

      Scalar::new(node.name()?).map(|node| node.syntax().clone())
    }
    Schema::KIND => {
      let node = Schema::cast(node)?;

      let builder = Schema::build();

      let builder = builder.operations(node.operations());

      builder.finish().map(|node| node.syntax().clone())
    }
    String::KIND => {
      let node = String::cast(node)?;

      String::new(node.string()?).map(|node| node.syntax().clone())
    }
    True::KIND => True::new().map(|node| node.syntax().clone()),
    Union::KIND => {
      let node = Union::cast(node)?;

      Union::new(node.name()?, node.members()?).map(|node| node.syntax().clone())
    }
    UnionMembers::KIND => {
      let node = UnionMembers::cast(node)?;

      let builder = UnionMembers::build();

      let builder = builder.names(node.names());

      builder.finish().map(|node| node.syntax().clone())
    }
    _ => None,
  }
}
