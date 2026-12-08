pub const REBUILT: &[::langue::SyntaxKind] = &[
  Binary::KIND,
  Block::KIND,
  Call::KIND,
  ExprStatement::KIND,
  Function::KIND,
  Init::KIND,
  Member::KIND,
  Name::KIND,
  Number::KIND,
  Paren::KIND,
  Program::KIND,
  Return::KIND,
  Str::KIND,
  Struct::KIND,
  Type::KIND,
];

pub fn children(node: ::langue::SyntaxNode) -> Option<Vec<::langue::SyntaxElement>> {
  match node.kind() {
    Binary::KIND => {
      let node = Binary::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.lhs().map(Into::into));
      elements.extend(node.op().map(Into::into));
      elements.extend(node.rhs().map(Into::into));

      Some(elements)
    }
    Block::KIND => {
      let node = Block::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.statements().map(Into::into));

      Some(elements)
    }
    Call::KIND => {
      let node = Call::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.args().map(Into::into));
      elements.extend(node.callee().map(Into::into));

      Some(elements)
    }
    ExprStatement::KIND => {
      let node = ExprStatement::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.expr().map(Into::into));

      Some(elements)
    }
    Field::KIND => {
      let node = Field::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.name().map(Into::into));
      elements.extend(node.r#type().map(Into::into));

      Some(elements)
    }
    Function::KIND => {
      let node = Function::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.body().map(Into::into));
      elements.extend(node.name().map(Into::into));
      elements.extend(node.params().map(Into::into));
      elements.extend(node.returns().map(Into::into));

      Some(elements)
    }
    Init::KIND => {
      let node = Init::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.name().map(Into::into));
      elements.extend(node.value().map(Into::into));

      Some(elements)
    }
    Let::KIND => {
      let node = Let::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.name().map(Into::into));
      elements.extend(node.r#type().map(Into::into));
      elements.extend(node.value().map(Into::into));

      Some(elements)
    }
    Literal::KIND => {
      let node = Literal::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.inits().map(Into::into));
      elements.extend(node.r#type().map(Into::into));

      Some(elements)
    }
    Member::KIND => {
      let node = Member::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.field().map(Into::into));
      elements.extend(node.target().map(Into::into));

      Some(elements)
    }
    Name::KIND => {
      let node = Name::cast(node)?;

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
    Param::KIND => {
      let node = Param::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.name().map(Into::into));
      elements.extend(node.r#type().map(Into::into));

      Some(elements)
    }
    Paren::KIND => {
      let node = Paren::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.inner().map(Into::into));

      Some(elements)
    }
    Program::KIND => {
      let node = Program::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.items().map(Into::into));

      Some(elements)
    }
    Return::KIND => {
      let node = Return::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.value().map(Into::into));

      Some(elements)
    }
    Str::KIND => {
      let node = Str::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.string().map(Into::into));

      Some(elements)
    }
    Struct::KIND => {
      let node = Struct::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.fields().map(Into::into));
      elements.extend(node.name().map(Into::into));

      Some(elements)
    }
    Type::KIND => {
      let node = Type::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.name().map(Into::into));

      Some(elements)
    }
    Bool::KIND => Some(Vec::new()),
    _ => None,
  }
}

pub fn rebuild(node: ::langue::SyntaxNode) -> Option<::langue::SyntaxNode> {
  match node.kind() {
    Binary::KIND => {
      let node = Binary::cast(node)?;

      Binary::new(node.lhs()?, node.op()?, node.rhs()?).map(|node| node.syntax().clone())
    }
    Block::KIND => {
      let node = Block::cast(node)?;

      let builder = Block::build();

      let builder = builder.statements(node.statements());

      builder.finish().map(|node| node.syntax().clone())
    }
    Call::KIND => {
      let node = Call::cast(node)?;

      let builder = Call::build(node.callee()?);

      let builder = builder.args(node.args());

      builder.finish().map(|node| node.syntax().clone())
    }
    ExprStatement::KIND => {
      let node = ExprStatement::cast(node)?;

      ExprStatement::new(node.expr()?).map(|node| node.syntax().clone())
    }
    Function::KIND => {
      let node = Function::cast(node)?;

      let builder = Function::build(node.name()?, node.body()?);

      let builder = builder.params(node.params());

      let builder = match node.returns() {
        Some(value) => builder.returns(value),
        None => builder,
      };

      builder.finish().map(|node| node.syntax().clone())
    }
    Init::KIND => {
      let node = Init::cast(node)?;

      Init::new(node.name()?, node.value()?).map(|node| node.syntax().clone())
    }
    Member::KIND => {
      let node = Member::cast(node)?;

      Member::new(node.target()?, node.field()?).map(|node| node.syntax().clone())
    }
    Name::KIND => {
      let node = Name::cast(node)?;

      Name::new(node.name()?).map(|node| node.syntax().clone())
    }
    Number::KIND => {
      let node = Number::cast(node)?;

      Number::new(node.number()?).map(|node| node.syntax().clone())
    }
    Paren::KIND => {
      let node = Paren::cast(node)?;

      Paren::new(node.inner()?).map(|node| node.syntax().clone())
    }
    Program::KIND => {
      let node = Program::cast(node)?;

      let builder = Program::build();

      let builder = builder.items(node.items());

      builder.finish().map(|node| node.syntax().clone())
    }
    Return::KIND => {
      let node = Return::cast(node)?;

      Return::new(node.value()?).map(|node| node.syntax().clone())
    }
    Str::KIND => {
      let node = Str::cast(node)?;

      Str::new(node.string()?).map(|node| node.syntax().clone())
    }
    Struct::KIND => {
      let node = Struct::cast(node)?;

      let builder = Struct::build(node.name()?);

      let builder = builder.fields(node.fields());

      builder.finish().map(|node| node.syntax().clone())
    }
    Type::KIND => {
      let node = Type::cast(node)?;

      Type::new(node.name()?).map(|node| node.syntax().clone())
    }
    _ => None,
  }
}
