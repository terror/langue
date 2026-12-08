pub const REBUILT: &[::langue::SyntaxKind] = &[
  Binary::KIND,
  Break::KIND,
  Call::KIND,
  Computed::KIND,
  Do::KIND,
  Else::KIND,
  ElseIf::KIND,
  ExprList::KIND,
  ExprStat::KIND,
  False::KIND,
  FieldList::KIND,
  FuncBody::KIND,
  Index::KIND,
  Keyed::KIND,
  Lambda::KIND,
  Local::KIND,
  LocalFunction::KIND,
  Member::KIND,
  Method::KIND,
  Name::KIND,
  NameList::KIND,
  Nil::KIND,
  Number::KIND,
  Paren::KIND,
  Positional::KIND,
  Repeat::KIND,
  Return::KIND,
  String::KIND,
  Table::KIND,
  True::KIND,
  Unary::KIND,
  Vararg::KIND,
  While::KIND,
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

      elements.extend(node.r#return().map(Into::into));
      elements.extend(node.stats().map(Into::into));

      Some(elements)
    }
    Call::KIND => {
      let node = Call::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.args().map(Into::into));
      elements.extend(node.callee().map(Into::into));

      Some(elements)
    }
    Computed::KIND => {
      let node = Computed::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.key().map(Into::into));
      elements.extend(node.value().map(Into::into));

      Some(elements)
    }
    Do::KIND => {
      let node = Do::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.body().map(Into::into));

      Some(elements)
    }
    Else::KIND => {
      let node = Else::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.body().map(Into::into));

      Some(elements)
    }
    ElseIf::KIND => {
      let node = ElseIf::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.body().map(Into::into));
      elements.extend(node.condition().map(Into::into));

      Some(elements)
    }
    ExprList::KIND => {
      let node = ExprList::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.exprs().map(Into::into));

      Some(elements)
    }
    ExprStat::KIND => {
      let node = ExprStat::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.targets().map(Into::into));
      elements.extend(node.values().map(Into::into));

      Some(elements)
    }
    FieldList::KIND => {
      let node = FieldList::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.fields().map(Into::into));

      Some(elements)
    }
    For::KIND => {
      let node = For::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.body().map(Into::into));
      elements.extend(node.iterators().map(Into::into));
      elements.extend(node.names().map(Into::into));
      elements.extend(node.start().map(Into::into));
      elements.extend(node.step().map(Into::into));
      elements.extend(node.stop().map(Into::into));

      Some(elements)
    }
    FuncBody::KIND => {
      let node = FuncBody::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.body().map(Into::into));
      elements.extend(node.params().map(Into::into));

      Some(elements)
    }
    Function::KIND => {
      let node = Function::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.body().map(Into::into));
      elements.extend(node.name().map(Into::into));

      Some(elements)
    }
    If::KIND => {
      let node = If::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.body().map(Into::into));
      elements.extend(node.condition().map(Into::into));
      elements.extend(node.else_ifs().map(Into::into));
      elements.extend(node.r#else().map(Into::into));

      Some(elements)
    }
    Index::KIND => {
      let node = Index::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.key().map(Into::into));
      elements.extend(node.target().map(Into::into));

      Some(elements)
    }
    Keyed::KIND => {
      let node = Keyed::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.key().map(Into::into));
      elements.extend(node.value().map(Into::into));

      Some(elements)
    }
    Lambda::KIND => {
      let node = Lambda::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.body().map(Into::into));

      Some(elements)
    }
    Local::KIND => {
      let node = Local::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.names().map(Into::into));
      elements.extend(node.values().map(Into::into));

      Some(elements)
    }
    LocalFunction::KIND => {
      let node = LocalFunction::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.body().map(Into::into));
      elements.extend(node.name().map(Into::into));

      Some(elements)
    }
    Member::KIND => {
      let node = Member::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.field().map(Into::into));
      elements.extend(node.target().map(Into::into));

      Some(elements)
    }
    Method::KIND => {
      let node = Method::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.args().map(Into::into));
      elements.extend(node.method().map(Into::into));
      elements.extend(node.receiver().map(Into::into));

      Some(elements)
    }
    Name::KIND => {
      let node = Name::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.name().map(Into::into));

      Some(elements)
    }
    NameList::KIND => {
      let node = NameList::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.names().map(Into::into));

      Some(elements)
    }
    Number::KIND => {
      let node = Number::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.number().map(Into::into));

      Some(elements)
    }
    ParamList::KIND => {
      let node = ParamList::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.name_list().map(Into::into));

      Some(elements)
    }
    Paren::KIND => {
      let node = Paren::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.expr().map(Into::into));

      Some(elements)
    }
    Positional::KIND => {
      let node = Positional::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.value().map(Into::into));

      Some(elements)
    }
    Repeat::KIND => {
      let node = Repeat::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.body().map(Into::into));
      elements.extend(node.condition().map(Into::into));

      Some(elements)
    }
    Return::KIND => {
      let node = Return::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.values().map(Into::into));

      Some(elements)
    }
    String::KIND => {
      let node = String::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.string().map(Into::into));

      Some(elements)
    }
    Table::KIND => {
      let node = Table::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.fields().map(Into::into));

      Some(elements)
    }
    Unary::KIND => {
      let node = Unary::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.op().map(Into::into));
      elements.extend(node.operand().map(Into::into));

      Some(elements)
    }
    While::KIND => {
      let node = While::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.body().map(Into::into));
      elements.extend(node.condition().map(Into::into));

      Some(elements)
    }
    Break::KIND | False::KIND | Nil::KIND | True::KIND | Vararg::KIND => Some(Vec::new()),
    _ => None,
  }
}

pub fn rebuild(node: ::langue::SyntaxNode) -> Option<::langue::SyntaxNode> {
  match node.kind() {
    Binary::KIND => {
      let node = Binary::cast(node)?;

      Binary::new(node.lhs()?, node.op()?, node.rhs()?).map(|node| node.syntax().clone())
    }
    Break::KIND => Break::new().map(|node| node.syntax().clone()),
    Call::KIND => {
      let node = Call::cast(node)?;

      let builder = Call::build(node.callee()?);

      let builder = match node.args() {
        Some(value) => builder.args(value),
        None => builder,
      };

      builder.finish().map(|node| node.syntax().clone())
    }
    Computed::KIND => {
      let node = Computed::cast(node)?;

      Computed::new(node.key()?, node.value()?).map(|node| node.syntax().clone())
    }
    Do::KIND => {
      let node = Do::cast(node)?;

      Do::new(node.body()?).map(|node| node.syntax().clone())
    }
    Else::KIND => {
      let node = Else::cast(node)?;

      Else::new(node.body()?).map(|node| node.syntax().clone())
    }
    ElseIf::KIND => {
      let node = ElseIf::cast(node)?;

      ElseIf::new(node.condition()?, node.body()?).map(|node| node.syntax().clone())
    }
    ExprList::KIND => {
      let node = ExprList::cast(node)?;

      let builder = ExprList::build();

      let builder = builder.exprs(node.exprs());

      builder.finish().map(|node| node.syntax().clone())
    }
    ExprStat::KIND => {
      let node = ExprStat::cast(node)?;

      let builder = ExprStat::build(node.targets()?);

      let builder = match node.values() {
        Some(value) => builder.values(value),
        None => builder,
      };

      builder.finish().map(|node| node.syntax().clone())
    }
    False::KIND => False::new().map(|node| node.syntax().clone()),
    FieldList::KIND => {
      let node = FieldList::cast(node)?;

      let builder = FieldList::build();

      let builder = builder.fields(node.fields());

      builder.finish().map(|node| node.syntax().clone())
    }
    FuncBody::KIND => {
      let node = FuncBody::cast(node)?;

      let builder = FuncBody::build(node.body()?);

      let builder = match node.params() {
        Some(value) => builder.params(value),
        None => builder,
      };

      builder.finish().map(|node| node.syntax().clone())
    }
    Index::KIND => {
      let node = Index::cast(node)?;

      Index::new(node.target()?, node.key()?).map(|node| node.syntax().clone())
    }
    Keyed::KIND => {
      let node = Keyed::cast(node)?;

      Keyed::new(node.key()?, node.value()?).map(|node| node.syntax().clone())
    }
    Lambda::KIND => {
      let node = Lambda::cast(node)?;

      Lambda::new(node.body()?).map(|node| node.syntax().clone())
    }
    Local::KIND => {
      let node = Local::cast(node)?;

      let builder = Local::build(node.names()?);

      let builder = match node.values() {
        Some(value) => builder.values(value),
        None => builder,
      };

      builder.finish().map(|node| node.syntax().clone())
    }
    LocalFunction::KIND => {
      let node = LocalFunction::cast(node)?;

      LocalFunction::new(node.name()?, node.body()?).map(|node| node.syntax().clone())
    }
    Member::KIND => {
      let node = Member::cast(node)?;

      Member::new(node.target()?, node.field()?).map(|node| node.syntax().clone())
    }
    Method::KIND => {
      let node = Method::cast(node)?;

      let builder = Method::build(node.receiver()?, node.method()?);

      let builder = match node.args() {
        Some(value) => builder.args(value),
        None => builder,
      };

      builder.finish().map(|node| node.syntax().clone())
    }
    Name::KIND => {
      let node = Name::cast(node)?;

      Name::new(node.name()?).map(|node| node.syntax().clone())
    }
    NameList::KIND => {
      let node = NameList::cast(node)?;

      let builder = NameList::build();

      let builder = builder.names(node.names());

      builder.finish().map(|node| node.syntax().clone())
    }
    Nil::KIND => Nil::new().map(|node| node.syntax().clone()),
    Number::KIND => {
      let node = Number::cast(node)?;

      Number::new(node.number()?).map(|node| node.syntax().clone())
    }
    Paren::KIND => {
      let node = Paren::cast(node)?;

      Paren::new(node.expr()?).map(|node| node.syntax().clone())
    }
    Positional::KIND => {
      let node = Positional::cast(node)?;

      Positional::new(node.value()?).map(|node| node.syntax().clone())
    }
    Repeat::KIND => {
      let node = Repeat::cast(node)?;

      Repeat::new(node.body()?, node.condition()?).map(|node| node.syntax().clone())
    }
    Return::KIND => {
      let node = Return::cast(node)?;

      let builder = Return::build();

      let builder = match node.values() {
        Some(value) => builder.values(value),
        None => builder,
      };

      builder.finish().map(|node| node.syntax().clone())
    }
    String::KIND => {
      let node = String::cast(node)?;

      String::new(node.string()?).map(|node| node.syntax().clone())
    }
    Table::KIND => {
      let node = Table::cast(node)?;

      let builder = Table::build();

      let builder = match node.fields() {
        Some(value) => builder.fields(value),
        None => builder,
      };

      builder.finish().map(|node| node.syntax().clone())
    }
    True::KIND => True::new().map(|node| node.syntax().clone()),
    Unary::KIND => {
      let node = Unary::cast(node)?;

      Unary::new(node.op()?, node.operand()?).map(|node| node.syntax().clone())
    }
    Vararg::KIND => Vararg::new().map(|node| node.syntax().clone()),
    While::KIND => {
      let node = While::cast(node)?;

      While::new(node.condition()?, node.body()?).map(|node| node.syntax().clone())
    }
    _ => None,
  }
}
