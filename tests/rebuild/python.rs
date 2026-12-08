pub const REBUILT: &[::langue::SyntaxKind] = &[
  Arguments::KIND,
  Assign::KIND,
  Binary::KIND,
  Block::KIND,
  Call::KIND,
  Comprehension::KIND,
  Def::KIND,
  Elif::KIND,
  Else::KIND,
  ExprStatement::KIND,
  File::KIND,
  For::KIND,
  Index::KIND,
  List::KIND,
  Name::KIND,
  Negate::KIND,
  Not::KIND,
  Number::KIND,
  Parameters::KIND,
  Paren::KIND,
  Pass::KIND,
  Return::KIND,
  String::KIND,
  While::KIND,
];

pub fn children(node: ::langue::SyntaxNode) -> Option<Vec<::langue::SyntaxElement>> {
  match node.kind() {
    Arguments::KIND => {
      let node = Arguments::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.exprs().map(Into::into));

      Some(elements)
    }
    Assign::KIND => {
      let node = Assign::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.newline().map(Into::into));
      elements.extend(node.target().map(Into::into));
      elements.extend(node.value().map(Into::into));

      Some(elements)
    }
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

      elements.extend(node.dedent().map(Into::into));
      elements.extend(node.indent().map(Into::into));
      elements.extend(node.newline().map(Into::into));
      elements.extend(node.statements().map(Into::into));

      Some(elements)
    }
    Call::KIND => {
      let node = Call::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.arguments().map(Into::into));
      elements.extend(node.callee().map(Into::into));

      Some(elements)
    }
    Comprehension::KIND => {
      let node = Comprehension::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.iterable().map(Into::into));
      elements.extend(node.target().map(Into::into));

      Some(elements)
    }
    Def::KIND => {
      let node = Def::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.body().map(Into::into));
      elements.extend(node.name().map(Into::into));
      elements.extend(node.parameters().map(Into::into));

      Some(elements)
    }
    Elif::KIND => {
      let node = Elif::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.body().map(Into::into));
      elements.extend(node.condition().map(Into::into));

      Some(elements)
    }
    Else::KIND => {
      let node = Else::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.body().map(Into::into));

      Some(elements)
    }
    ExprStatement::KIND => {
      let node = ExprStatement::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.expr().map(Into::into));
      elements.extend(node.newline().map(Into::into));

      Some(elements)
    }
    File::KIND => {
      let node = File::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.statements().map(Into::into));

      Some(elements)
    }
    For::KIND => {
      let node = For::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.body().map(Into::into));
      elements.extend(node.iterable().map(Into::into));
      elements.extend(node.target().map(Into::into));

      Some(elements)
    }
    If::KIND => {
      let node = If::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.body().map(Into::into));
      elements.extend(node.condition().map(Into::into));
      elements.extend(node.elifs().map(Into::into));
      elements.extend(node.r#else().map(Into::into));

      Some(elements)
    }
    Index::KIND => {
      let node = Index::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.index().map(Into::into));
      elements.extend(node.target().map(Into::into));

      Some(elements)
    }
    Items::KIND => {
      let node = Items::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.comprehension().map(Into::into));
      elements.extend(node.exprs().map(Into::into));

      Some(elements)
    }
    List::KIND => {
      let node = List::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.items().map(Into::into));

      Some(elements)
    }
    Name::KIND => {
      let node = Name::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.name().map(Into::into));

      Some(elements)
    }
    Negate::KIND => {
      let node = Negate::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.operand().map(Into::into));

      Some(elements)
    }
    Not::KIND => {
      let node = Not::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.operand().map(Into::into));

      Some(elements)
    }
    Number::KIND => {
      let node = Number::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.number().map(Into::into));

      Some(elements)
    }
    Parameters::KIND => {
      let node = Parameters::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.names().map(Into::into));

      Some(elements)
    }
    Paren::KIND => {
      let node = Paren::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.inner().map(Into::into));

      Some(elements)
    }
    Pass::KIND => {
      let node = Pass::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.newline().map(Into::into));

      Some(elements)
    }
    Return::KIND => {
      let node = Return::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.newline().map(Into::into));
      elements.extend(node.value().map(Into::into));

      Some(elements)
    }
    String::KIND => {
      let node = String::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.string().map(Into::into));

      Some(elements)
    }
    While::KIND => {
      let node = While::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.body().map(Into::into));
      elements.extend(node.condition().map(Into::into));

      Some(elements)
    }
    Constant::KIND => Some(Vec::new()),
    _ => None,
  }
}

pub fn rebuild(node: ::langue::SyntaxNode) -> Option<::langue::SyntaxNode> {
  match node.kind() {
    Arguments::KIND => {
      let node = Arguments::cast(node)?;

      let builder = Arguments::build();

      let builder = builder.exprs(node.exprs());

      builder.finish().map(|node| node.syntax().clone())
    }
    Assign::KIND => {
      let node = Assign::cast(node)?;

      Assign::new(node.target()?, node.value()?, node.newline()?).map(|node| node.syntax().clone())
    }
    Binary::KIND => {
      let node = Binary::cast(node)?;

      Binary::new(node.lhs()?, node.op()?, node.rhs()?).map(|node| node.syntax().clone())
    }
    Block::KIND => {
      let node = Block::cast(node)?;

      let builder = Block::build(node.newline()?, node.indent()?, node.dedent()?);

      let builder = builder.statements(node.statements());

      builder.finish().map(|node| node.syntax().clone())
    }
    Call::KIND => {
      let node = Call::cast(node)?;

      let builder = Call::build(node.callee()?);

      let builder = match node.arguments() {
        Some(value) => builder.arguments(value),
        None => builder,
      };

      builder.finish().map(|node| node.syntax().clone())
    }
    Comprehension::KIND => {
      let node = Comprehension::cast(node)?;

      Comprehension::new(node.target()?, node.iterable()?).map(|node| node.syntax().clone())
    }
    Def::KIND => {
      let node = Def::cast(node)?;

      let builder = Def::build(node.name()?, node.body()?);

      let builder = match node.parameters() {
        Some(value) => builder.parameters(value),
        None => builder,
      };

      builder.finish().map(|node| node.syntax().clone())
    }
    Elif::KIND => {
      let node = Elif::cast(node)?;

      Elif::new(node.condition()?, node.body()?).map(|node| node.syntax().clone())
    }
    Else::KIND => {
      let node = Else::cast(node)?;

      Else::new(node.body()?).map(|node| node.syntax().clone())
    }
    ExprStatement::KIND => {
      let node = ExprStatement::cast(node)?;

      ExprStatement::new(node.expr()?, node.newline()?).map(|node| node.syntax().clone())
    }
    File::KIND => {
      let node = File::cast(node)?;

      let builder = File::build();

      let builder = builder.statements(node.statements());

      builder.finish().map(|node| node.syntax().clone())
    }
    For::KIND => {
      let node = For::cast(node)?;

      For::new(node.target()?, node.iterable()?, node.body()?).map(|node| node.syntax().clone())
    }
    Index::KIND => {
      let node = Index::cast(node)?;

      Index::new(node.target()?, node.index()?).map(|node| node.syntax().clone())
    }
    List::KIND => {
      let node = List::cast(node)?;

      let builder = List::build();

      let builder = match node.items() {
        Some(value) => builder.items(value),
        None => builder,
      };

      builder.finish().map(|node| node.syntax().clone())
    }
    Name::KIND => {
      let node = Name::cast(node)?;

      Name::new(node.name()?).map(|node| node.syntax().clone())
    }
    Negate::KIND => {
      let node = Negate::cast(node)?;

      Negate::new(node.operand()?).map(|node| node.syntax().clone())
    }
    Not::KIND => {
      let node = Not::cast(node)?;

      Not::new(node.operand()?).map(|node| node.syntax().clone())
    }
    Number::KIND => {
      let node = Number::cast(node)?;

      Number::new(node.number()?).map(|node| node.syntax().clone())
    }
    Parameters::KIND => {
      let node = Parameters::cast(node)?;

      let builder = Parameters::build();

      let builder = builder.names(node.names());

      builder.finish().map(|node| node.syntax().clone())
    }
    Paren::KIND => {
      let node = Paren::cast(node)?;

      Paren::new(node.inner()?).map(|node| node.syntax().clone())
    }
    Pass::KIND => {
      let node = Pass::cast(node)?;

      Pass::new(node.newline()?).map(|node| node.syntax().clone())
    }
    Return::KIND => {
      let node = Return::cast(node)?;

      let builder = Return::build(node.newline()?);

      let builder = match node.value() {
        Some(value) => builder.value(value),
        None => builder,
      };

      builder.finish().map(|node| node.syntax().clone())
    }
    String::KIND => {
      let node = String::cast(node)?;

      String::new(node.string()?).map(|node| node.syntax().clone())
    }
    While::KIND => {
      let node = While::cast(node)?;

      While::new(node.condition()?, node.body()?).map(|node| node.syntax().clone())
    }
    _ => None,
  }
}
