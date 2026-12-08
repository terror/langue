pub const REBUILT: &[::langue::SyntaxKind] = &[
  Args::KIND,
  Binary::KIND,
  Call::KIND,
  File::KIND,
  Function::KIND,
  Import::KIND,
  Let::KIND,
  Member::KIND,
  Module::KIND,
  Name::KIND,
  Number::KIND,
  Params::KIND,
  Paren::KIND,
];

pub fn children(node: ::langue::SyntaxNode) -> Option<Vec<::langue::SyntaxElement>> {
  match node.kind() {
    Args::KIND => {
      let node = Args::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.exprs().map(Into::into));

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
    Call::KIND => {
      let node = Call::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.args().map(Into::into));
      elements.extend(node.callee().map(Into::into));

      Some(elements)
    }
    File::KIND => {
      let node = File::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.items().map(Into::into));

      Some(elements)
    }
    Function::KIND => {
      let node = Function::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.body().map(Into::into));
      elements.extend(node.name().map(Into::into));
      elements.extend(node.params().map(Into::into));

      Some(elements)
    }
    Import::KIND => {
      let node = Import::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.path().map(Into::into));

      Some(elements)
    }
    Let::KIND => {
      let node = Let::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.name().map(Into::into));
      elements.extend(node.value().map(Into::into));

      Some(elements)
    }
    Member::KIND => {
      let node = Member::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.member().map(Into::into));
      elements.extend(node.target().map(Into::into));

      Some(elements)
    }
    Module::KIND => {
      let node = Module::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.items().map(Into::into));
      elements.extend(node.name().map(Into::into));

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
    Params::KIND => {
      let node = Params::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.names().map(Into::into));

      Some(elements)
    }
    Paren::KIND => {
      let node = Paren::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.expr().map(Into::into));

      Some(elements)
    }
    _ => None,
  }
}

pub fn rebuild(node: ::langue::SyntaxNode) -> Option<::langue::SyntaxNode> {
  match node.kind() {
    Args::KIND => {
      let node = Args::cast(node)?;

      let builder = Args::build();

      let builder = builder.exprs(node.exprs());

      builder.finish().map(|node| node.syntax().clone())
    }
    Binary::KIND => {
      let node = Binary::cast(node)?;

      Binary::new(node.lhs()?, node.op()?, node.rhs()?).map(|node| node.syntax().clone())
    }
    Call::KIND => {
      let node = Call::cast(node)?;

      let builder = Call::build(node.callee()?);

      let builder = match node.args() {
        Some(value) => builder.args(value),
        None => builder,
      };

      builder.finish().map(|node| node.syntax().clone())
    }
    File::KIND => {
      let node = File::cast(node)?;

      let builder = File::build();

      let builder = builder.items(node.items());

      builder.finish().map(|node| node.syntax().clone())
    }
    Function::KIND => {
      let node = Function::cast(node)?;

      let builder = Function::build(node.name()?, node.body()?);

      let builder = match node.params() {
        Some(value) => builder.params(value),
        None => builder,
      };

      builder.finish().map(|node| node.syntax().clone())
    }
    Import::KIND => {
      let node = Import::cast(node)?;

      Import::new(node.path()?).map(|node| node.syntax().clone())
    }
    Let::KIND => {
      let node = Let::cast(node)?;

      Let::new(node.name()?, node.value()?).map(|node| node.syntax().clone())
    }
    Member::KIND => {
      let node = Member::cast(node)?;

      Member::new(node.target()?, node.member()?).map(|node| node.syntax().clone())
    }
    Module::KIND => {
      let node = Module::cast(node)?;

      let builder = Module::build(node.name()?);

      let builder = builder.items(node.items());

      builder.finish().map(|node| node.syntax().clone())
    }
    Name::KIND => {
      let node = Name::cast(node)?;

      Name::new(node.name()?).map(|node| node.syntax().clone())
    }
    Number::KIND => {
      let node = Number::cast(node)?;

      Number::new(node.number()?).map(|node| node.syntax().clone())
    }
    Params::KIND => {
      let node = Params::cast(node)?;

      let builder = Params::build();

      let builder = builder.names(node.names());

      builder.finish().map(|node| node.syntax().clone())
    }
    Paren::KIND => {
      let node = Paren::cast(node)?;

      Paren::new(node.expr()?).map(|node| node.syntax().clone())
    }
    _ => None,
  }
}
