pub const REBUILT: &[::langue::SyntaxKind] = &[
  Apply::KIND,
  Assign::KIND,
  Binary::KIND,
  Bindings::KIND,
  Field::KIND,
  File::KIND,
  Formal::KIND,
  Function::KIND,
  Has::KIND,
  Indented::KIND,
  Inherit::KIND,
  Interpolation::KIND,
  Lambda::KIND,
  Let::KIND,
  LetIn::KIND,
  List::KIND,
  Name::KIND,
  Negate::KIND,
  Not::KIND,
  Number::KIND,
  Paren::KIND,
  Path::KIND,
  Rec::KIND,
  Search::KIND,
  Set::KIND,
  Simple::KIND,
  String::KIND,
  With::KIND,
];

pub fn children(node: ::langue::SyntaxNode) -> Option<Vec<::langue::SyntaxElement>> {
  match node.kind() {
    Apply::KIND => {
      let node = Apply::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.argument().map(Into::into));
      elements.extend(node.function().map(Into::into));

      Some(elements)
    }
    Assign::KIND => {
      let node = Assign::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.name().map(Into::into));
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
    Bindings::KIND => {
      let node = Bindings::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.bindings().map(Into::into));

      Some(elements)
    }
    Field::KIND => {
      let node = Field::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.name().map(Into::into));
      elements.extend(node.value().map(Into::into));

      Some(elements)
    }
    File::KIND => {
      let node = File::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.body().map(Into::into));

      Some(elements)
    }
    Formal::KIND => {
      let node = Formal::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.default().map(Into::into));
      elements.extend(node.name().map(Into::into));

      Some(elements)
    }
    Function::KIND => {
      let node = Function::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.lambda().map(Into::into));

      Some(elements)
    }
    Has::KIND => {
      let node = Has::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.attribute().map(Into::into));
      elements.extend(node.target().map(Into::into));

      Some(elements)
    }
    If::KIND => {
      let node = If::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.condition().map(Into::into));
      elements.extend(node.r#else().map(Into::into));
      elements.extend(node.then().map(Into::into));

      Some(elements)
    }
    Import::KIND => {
      let node = Import::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.path().map(Into::into));
      elements.extend(node.search().map(Into::into));

      Some(elements)
    }
    Indented::KIND => {
      let node = Indented::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.close().map(Into::into));
      elements.extend(node.open().map(Into::into));
      elements.extend(node.parts().map(Into::into));

      Some(elements)
    }
    Inherit::KIND => {
      let node = Inherit::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.names().map(Into::into));

      Some(elements)
    }
    Interpolation::KIND => {
      let node = Interpolation::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.expr().map(Into::into));
      elements.extend(node.interpolate().map(Into::into));
      elements.extend(node.rbrace().map(Into::into));

      Some(elements)
    }
    Lambda::KIND => {
      let node = Lambda::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.body().map(Into::into));
      elements.extend(node.parameter().map(Into::into));

      Some(elements)
    }
    Let::KIND => {
      let node = Let::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.let_in().map(Into::into));

      Some(elements)
    }
    LetIn::KIND => {
      let node = LetIn::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.bindings().map(Into::into));
      elements.extend(node.body().map(Into::into));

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
    Paren::KIND => {
      let node = Paren::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.inner().map(Into::into));

      Some(elements)
    }
    Path::KIND => {
      let node = Path::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.path().map(Into::into));

      Some(elements)
    }
    Pattern::KIND => {
      let node = Pattern::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.formals().map(Into::into));
      elements.extend(node.lbrace().map(Into::into));
      elements.extend(node.name().map(Into::into));
      elements.extend(node.rbrace().map(Into::into));

      Some(elements)
    }
    Rec::KIND => {
      let node = Rec::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.bindings().map(Into::into));
      elements.extend(node.lbrace().map(Into::into));
      elements.extend(node.rbrace().map(Into::into));

      Some(elements)
    }
    Search::KIND => {
      let node = Search::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.search().map(Into::into));

      Some(elements)
    }
    Select::KIND => {
      let node = Select::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.attribute().map(Into::into));

      Some(elements)
    }
    Set::KIND => {
      let node = Set::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.attributes().map(Into::into));
      elements.extend(node.lbrace().map(Into::into));
      elements.extend(node.rbrace().map(Into::into));

      Some(elements)
    }
    Simple::KIND => {
      let node = Simple::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.name().map(Into::into));

      Some(elements)
    }
    String::KIND => {
      let node = String::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.parts().map(Into::into));
      elements.extend(node.unquote().map(Into::into));

      Some(elements)
    }
    Text::KIND => {
      let node = Text::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.lines().map(Into::into));
      elements.extend(node.text().map(Into::into));

      Some(elements)
    }
    With::KIND => {
      let node = With::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.body().map(Into::into));
      elements.extend(node.scope().map(Into::into));

      Some(elements)
    }
    _ => None,
  }
}

pub fn rebuild(node: ::langue::SyntaxNode) -> Option<::langue::SyntaxNode> {
  match node.kind() {
    Apply::KIND => {
      let node = Apply::cast(node)?;

      Apply::new(node.function()?, node.argument()?).map(|node| node.syntax().clone())
    }
    Assign::KIND => {
      let node = Assign::cast(node)?;

      Assign::new(node.name()?, node.value()?).map(|node| node.syntax().clone())
    }
    Binary::KIND => {
      let node = Binary::cast(node)?;

      Binary::new(node.lhs()?, node.op()?, node.rhs()?).map(|node| node.syntax().clone())
    }
    Bindings::KIND => {
      let node = Bindings::cast(node)?;

      let builder = Bindings::build();

      let builder = builder.bindings(node.bindings());

      builder.finish().map(|node| node.syntax().clone())
    }
    Field::KIND => {
      let node = Field::cast(node)?;

      Field::new(node.name()?, node.value()?).map(|node| node.syntax().clone())
    }
    File::KIND => {
      let node = File::cast(node)?;

      File::new(node.body()?).map(|node| node.syntax().clone())
    }
    Formal::KIND => {
      let node = Formal::cast(node)?;

      let builder = Formal::build(node.name()?);

      let builder = match node.default() {
        Some(value) => builder.default(value),
        None => builder,
      };

      builder.finish().map(|node| node.syntax().clone())
    }
    Function::KIND => {
      let node = Function::cast(node)?;

      Function::new(node.lambda()?).map(|node| node.syntax().clone())
    }
    Has::KIND => {
      let node = Has::cast(node)?;

      Has::new(node.target()?, node.attribute()?).map(|node| node.syntax().clone())
    }
    Indented::KIND => {
      let node = Indented::cast(node)?;

      let builder = Indented::build(node.open()?, node.close()?);

      let builder = builder.parts(node.parts());

      builder.finish().map(|node| node.syntax().clone())
    }
    Inherit::KIND => {
      let node = Inherit::cast(node)?;

      let builder = Inherit::build();

      let builder = builder.names(node.names());

      builder.finish().map(|node| node.syntax().clone())
    }
    Interpolation::KIND => {
      let node = Interpolation::cast(node)?;

      Interpolation::new(node.interpolate()?, node.expr()?, node.rbrace()?).map(|node| node.syntax().clone())
    }
    Lambda::KIND => {
      let node = Lambda::cast(node)?;

      Lambda::new(node.parameter()?, node.body()?).map(|node| node.syntax().clone())
    }
    Let::KIND => {
      let node = Let::cast(node)?;

      Let::new(node.let_in()?).map(|node| node.syntax().clone())
    }
    LetIn::KIND => {
      let node = LetIn::cast(node)?;

      LetIn::new(node.bindings()?, node.body()?).map(|node| node.syntax().clone())
    }
    List::KIND => {
      let node = List::cast(node)?;

      let builder = List::build();

      let builder = builder.items(node.items());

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
    Paren::KIND => {
      let node = Paren::cast(node)?;

      Paren::new(node.inner()?).map(|node| node.syntax().clone())
    }
    Path::KIND => {
      let node = Path::cast(node)?;

      Path::new(node.path()?).map(|node| node.syntax().clone())
    }
    Rec::KIND => {
      let node = Rec::cast(node)?;

      let builder = Rec::build(node.lbrace()?, node.rbrace()?);

      let builder = builder.bindings(node.bindings());

      builder.finish().map(|node| node.syntax().clone())
    }
    Search::KIND => {
      let node = Search::cast(node)?;

      Search::new(node.search()?).map(|node| node.syntax().clone())
    }
    Set::KIND => {
      let node = Set::cast(node)?;

      let builder = Set::build(node.lbrace()?, node.rbrace()?);

      let builder = builder.attributes(node.attributes());

      builder.finish().map(|node| node.syntax().clone())
    }
    Simple::KIND => {
      let node = Simple::cast(node)?;

      Simple::new(node.name()?).map(|node| node.syntax().clone())
    }
    String::KIND => {
      let node = String::cast(node)?;

      let builder = String::build(node.quote()?, node.unquote()?);

      let builder = builder.parts(node.parts());

      builder.finish().map(|node| node.syntax().clone())
    }
    With::KIND => {
      let node = With::cast(node)?;

      With::new(node.scope()?, node.body()?).map(|node| node.syntax().clone())
    }
    _ => None,
  }
}
