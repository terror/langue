pub const REBUILT: &[::langue::SyntaxKind] = &[
  Arguments::KIND,
  Backtick::KIND,
  Call::KIND,
  Concat::KIND,
  Conditional::KIND,
  Group::KIND,
  Interpolation::KIND,
  Join::KIND,
  String::KIND,
  Variable::KIND,
];

pub fn children(node: ::langue::SyntaxNode) -> Option<Vec<::langue::SyntaxElement>> {
  match node.kind() {
    Alias::KIND => {
      let node = Alias::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.name().map(Into::into));
      elements.extend(node.newline().map(Into::into));
      elements.extend(node.target().map(Into::into));

      Some(elements)
    }
    Argument::KIND => {
      let node = Argument::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.backtick().map(Into::into));
      elements.extend(node.expression().map(Into::into));
      elements.extend(node.name().map(Into::into));
      elements.extend(node.string().map(Into::into));

      Some(elements)
    }
    Arguments::KIND => {
      let node = Arguments::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.expressions().map(Into::into));

      Some(elements)
    }
    Assignment::KIND => {
      let node = Assignment::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.name().map(Into::into));
      elements.extend(node.newline().map(Into::into));
      elements.extend(node.value().map(Into::into));

      Some(elements)
    }
    Attribute::KIND => {
      let node = Attribute::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.names().map(Into::into));
      elements.extend(node.newline().map(Into::into));

      Some(elements)
    }
    Backtick::KIND => {
      let node = Backtick::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.backtick().map(Into::into));

      Some(elements)
    }
    Body::KIND => {
      let node = Body::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.continuations().map(Into::into));
      elements.extend(node.dedent().map(Into::into));
      elements.extend(node.indent().map(Into::into));
      elements.extend(node.lines().map(Into::into));

      Some(elements)
    }
    Call::KIND => {
      let node = Call::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.arguments().map(Into::into));
      elements.extend(node.function().map(Into::into));

      Some(elements)
    }
    Concat::KIND => {
      let node = Concat::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.lhs().map(Into::into));
      elements.extend(node.op().map(Into::into));
      elements.extend(node.rhs().map(Into::into));

      Some(elements)
    }
    Conditional::KIND => {
      let node = Conditional::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.lhs().map(Into::into));
      elements.extend(node.op().map(Into::into));
      elements.extend(node.otherwise().map(Into::into));
      elements.extend(node.rhs().map(Into::into));
      elements.extend(node.then().map(Into::into));

      Some(elements)
    }
    Dependency::KIND => {
      let node = Dependency::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.arguments().map(Into::into));
      elements.extend(node.name().map(Into::into));

      Some(elements)
    }
    Group::KIND => {
      let node = Group::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.expression().map(Into::into));

      Some(elements)
    }
    Import::KIND => {
      let node = Import::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.newline().map(Into::into));
      elements.extend(node.path().map(Into::into));

      Some(elements)
    }
    Interpolation::KIND => {
      let node = Interpolation::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.close().map(Into::into));
      elements.extend(node.expression().map(Into::into));
      elements.extend(node.open().map(Into::into));

      Some(elements)
    }
    Join::KIND => {
      let node = Join::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.lhs().map(Into::into));
      elements.extend(node.op().map(Into::into));
      elements.extend(node.rhs().map(Into::into));

      Some(elements)
    }
    Justfile::KIND => {
      let node = Justfile::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.aliases().map(Into::into));
      elements.extend(node.assignments().map(Into::into));
      elements.extend(node.attributes().map(Into::into));
      elements.extend(node.imports().map(Into::into));
      elements.extend(node.modules().map(Into::into));
      elements.extend(node.newlines().map(Into::into));
      elements.extend(node.recipes().map(Into::into));
      elements.extend(node.settings().map(Into::into));

      Some(elements)
    }
    Line::KIND => {
      let node = Line::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.interpolations().map(Into::into));
      elements.extend(node.texts().map(Into::into));

      Some(elements)
    }
    Module::KIND => {
      let node = Module::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.name().map(Into::into));
      elements.extend(node.newline().map(Into::into));
      elements.extend(node.path().map(Into::into));

      Some(elements)
    }
    Parameter::KIND => {
      let node = Parameter::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.default().map(Into::into));
      elements.extend(node.name().map(Into::into));

      Some(elements)
    }
    Recipe::KIND => {
      let node = Recipe::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.body().map(Into::into));
      elements.extend(node.dependencies().map(Into::into));
      elements.extend(node.name().map(Into::into));
      elements.extend(node.newline().map(Into::into));
      elements.extend(node.parameters().map(Into::into));

      Some(elements)
    }
    Setting::KIND => {
      let node = Setting::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.name().map(Into::into));
      elements.extend(node.newline().map(Into::into));

      Some(elements)
    }
    String::KIND => {
      let node = String::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.string().map(Into::into));

      Some(elements)
    }
    Variable::KIND => {
      let node = Variable::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.name().map(Into::into));

      Some(elements)
    }
    _ => None,
  }
}

pub fn rebuild(node: ::langue::SyntaxNode) -> Option<::langue::SyntaxNode> {
  match node.kind() {
    Arguments::KIND => {
      let node = Arguments::cast(node)?;

      let builder = Arguments::build();

      let builder = builder.expressions(node.expressions());

      builder.finish().map(|node| node.syntax().clone())
    }
    Backtick::KIND => {
      let node = Backtick::cast(node)?;

      Backtick::new(node.backtick()?).map(|node| node.syntax().clone())
    }
    Call::KIND => {
      let node = Call::cast(node)?;

      let builder = Call::build(node.function()?);

      let builder = match node.arguments() {
        Some(value) => builder.arguments(value),
        None => builder,
      };

      builder.finish().map(|node| node.syntax().clone())
    }
    Concat::KIND => {
      let node = Concat::cast(node)?;

      Concat::new(node.lhs()?, node.op()?, node.rhs()?).map(|node| node.syntax().clone())
    }
    Conditional::KIND => {
      let node = Conditional::cast(node)?;

      Conditional::new(node.lhs()?, node.op()?, node.rhs()?, node.then()?, node.otherwise()?).map(|node| node.syntax().clone())
    }
    Group::KIND => {
      let node = Group::cast(node)?;

      Group::new(node.expression()?).map(|node| node.syntax().clone())
    }
    Interpolation::KIND => {
      let node = Interpolation::cast(node)?;

      Interpolation::new(node.open()?, node.expression()?, node.close()?).map(|node| node.syntax().clone())
    }
    Join::KIND => {
      let node = Join::cast(node)?;

      Join::new(node.lhs()?, node.op()?, node.rhs()?).map(|node| node.syntax().clone())
    }
    String::KIND => {
      let node = String::cast(node)?;

      String::new(node.string()?).map(|node| node.syntax().clone())
    }
    Variable::KIND => {
      let node = Variable::cast(node)?;

      Variable::new(node.name()?).map(|node| node.syntax().clone())
    }
    _ => None,
  }
}
