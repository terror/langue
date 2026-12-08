pub const REBUILT: &[::langue::SyntaxKind] = &[
  Add::KIND,
  And::KIND,
  Column::KIND,
  Compare::KIND,
  Group::KIND,
  Having::KIND,
  Is::KIND,
  Limit::KIND,
  Multiply::KIND,
  Negate::KIND,
  Not::KIND,
  Null::KIND,
  Number::KIND,
  Or::KIND,
  Order::KIND,
  Paren::KIND,
  String::KIND,
  Tables::KIND,
];

pub fn children(node: ::langue::SyntaxNode) -> Option<Vec<::langue::SyntaxElement>> {
  match node.kind() {
    Add::KIND => {
      let node = Add::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.lhs().map(Into::into));
      elements.extend(node.op().map(Into::into));
      elements.extend(node.rhs().map(Into::into));

      Some(elements)
    }
    Alias::KIND => {
      let node = Alias::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.r#as().map(Into::into));

      Some(elements)
    }
    And::KIND => {
      let node = And::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.and().map(Into::into));
      elements.extend(node.lhs().map(Into::into));
      elements.extend(node.rhs().map(Into::into));

      Some(elements)
    }
    Call::KIND => {
      let node = Call::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.exprs().map(Into::into));
      elements.extend(node.function().map(Into::into));

      Some(elements)
    }
    Column::KIND => {
      let node = Column::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.alias().map(Into::into));
      elements.extend(node.value().map(Into::into));

      Some(elements)
    }
    Columns::KIND => {
      let node = Columns::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.columns().map(Into::into));

      Some(elements)
    }
    Compare::KIND => {
      let node = Compare::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.lhs().map(Into::into));
      elements.extend(node.op().map(Into::into));
      elements.extend(node.rhs().map(Into::into));

      Some(elements)
    }
    Group::KIND => {
      let node = Group::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.by().map(Into::into));
      elements.extend(node.exprs().map(Into::into));
      elements.extend(node.group().map(Into::into));
      elements.extend(node.having().map(Into::into));

      Some(elements)
    }
    Having::KIND => {
      let node = Having::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.condition().map(Into::into));
      elements.extend(node.having().map(Into::into));

      Some(elements)
    }
    Is::KIND => {
      let node = Is::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.is().map(Into::into));
      elements.extend(node.not().map(Into::into));
      elements.extend(node.null().map(Into::into));
      elements.extend(node.operand().map(Into::into));

      Some(elements)
    }
    Join::KIND => {
      let node = Join::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.condition().map(Into::into));
      elements.extend(node.inner().map(Into::into));
      elements.extend(node.join().map(Into::into));
      elements.extend(node.left().map(Into::into));
      elements.extend(node.on().map(Into::into));
      elements.extend(node.table().map(Into::into));

      Some(elements)
    }
    Limit::KIND => {
      let node = Limit::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.count().map(Into::into));
      elements.extend(node.limit().map(Into::into));

      Some(elements)
    }
    Multiply::KIND => {
      let node = Multiply::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.lhs().map(Into::into));
      elements.extend(node.op().map(Into::into));
      elements.extend(node.rhs().map(Into::into));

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

      elements.extend(node.not().map(Into::into));
      elements.extend(node.operand().map(Into::into));

      Some(elements)
    }
    Null::KIND => {
      let node = Null::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.null().map(Into::into));

      Some(elements)
    }
    Number::KIND => {
      let node = Number::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.number().map(Into::into));

      Some(elements)
    }
    Or::KIND => {
      let node = Or::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.lhs().map(Into::into));
      elements.extend(node.or().map(Into::into));
      elements.extend(node.rhs().map(Into::into));

      Some(elements)
    }
    Order::KIND => {
      let node = Order::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.by().map(Into::into));
      elements.extend(node.order().map(Into::into));
      elements.extend(node.orderings().map(Into::into));

      Some(elements)
    }
    Ordering::KIND => {
      let node = Ordering::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.direction().map(Into::into));
      elements.extend(node.value().map(Into::into));

      Some(elements)
    }
    Paren::KIND => {
      let node = Paren::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.inner().map(Into::into));

      Some(elements)
    }
    Select::KIND => {
      let node = Select::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.columns().map(Into::into));
      elements.extend(node.distinct().map(Into::into));
      elements.extend(node.from().map(Into::into));
      elements.extend(node.group().map(Into::into));
      elements.extend(node.limit().map(Into::into));
      elements.extend(node.order().map(Into::into));
      elements.extend(node.r#where().map(Into::into));
      elements.extend(node.select().map(Into::into));
      elements.extend(node.tables().map(Into::into));

      Some(elements)
    }
    Statements::KIND => {
      let node = Statements::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.selects().map(Into::into));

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

      elements.extend(node.alias().map(Into::into));

      Some(elements)
    }
    Tables::KIND => {
      let node = Tables::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.joins().map(Into::into));
      elements.extend(node.tables().map(Into::into));

      Some(elements)
    }
    Where::KIND => {
      let node = Where::cast(node)?;

      let mut elements = Vec::<::langue::SyntaxElement>::new();

      elements.extend(node.condition().map(Into::into));
      elements.extend(node.r#where().map(Into::into));

      Some(elements)
    }
    Reference::KIND => Some(Vec::new()),
    _ => None,
  }
}

pub fn rebuild(node: ::langue::SyntaxNode) -> Option<::langue::SyntaxNode> {
  match node.kind() {
    Add::KIND => {
      let node = Add::cast(node)?;

      Add::new(node.lhs()?, node.op()?, node.rhs()?).map(|node| node.syntax().clone())
    }
    And::KIND => {
      let node = And::cast(node)?;

      And::new(node.lhs()?, node.and()?, node.rhs()?).map(|node| node.syntax().clone())
    }
    Column::KIND => {
      let node = Column::cast(node)?;

      let builder = Column::build(node.value()?);

      let builder = match node.alias() {
        Some(value) => builder.alias(value),
        None => builder,
      };

      builder.finish().map(|node| node.syntax().clone())
    }
    Compare::KIND => {
      let node = Compare::cast(node)?;

      Compare::new(node.lhs()?, node.op()?, node.rhs()?).map(|node| node.syntax().clone())
    }
    Group::KIND => {
      let node = Group::cast(node)?;

      let builder = Group::build(node.group()?, node.by()?);

      let builder = builder.exprs(node.exprs());

      let builder = match node.having() {
        Some(value) => builder.having(value),
        None => builder,
      };

      builder.finish().map(|node| node.syntax().clone())
    }
    Having::KIND => {
      let node = Having::cast(node)?;

      Having::new(node.having()?, node.condition()?).map(|node| node.syntax().clone())
    }
    Is::KIND => {
      let node = Is::cast(node)?;

      let builder = Is::build(node.operand()?, node.is()?, node.null()?);

      let builder = match node.not() {
        Some(value) => builder.not(value),
        None => builder,
      };

      builder.finish().map(|node| node.syntax().clone())
    }
    Limit::KIND => {
      let node = Limit::cast(node)?;

      Limit::new(node.limit()?, node.count()?).map(|node| node.syntax().clone())
    }
    Multiply::KIND => {
      let node = Multiply::cast(node)?;

      Multiply::new(node.lhs()?, node.op()?, node.rhs()?).map(|node| node.syntax().clone())
    }
    Negate::KIND => {
      let node = Negate::cast(node)?;

      Negate::new(node.operand()?).map(|node| node.syntax().clone())
    }
    Not::KIND => {
      let node = Not::cast(node)?;

      Not::new(node.not()?, node.operand()?).map(|node| node.syntax().clone())
    }
    Null::KIND => {
      let node = Null::cast(node)?;

      Null::new(node.null()?).map(|node| node.syntax().clone())
    }
    Number::KIND => {
      let node = Number::cast(node)?;

      Number::new(node.number()?).map(|node| node.syntax().clone())
    }
    Or::KIND => {
      let node = Or::cast(node)?;

      Or::new(node.lhs()?, node.or()?, node.rhs()?).map(|node| node.syntax().clone())
    }
    Order::KIND => {
      let node = Order::cast(node)?;

      let builder = Order::build(node.order()?, node.by()?);

      let builder = builder.orderings(node.orderings());

      builder.finish().map(|node| node.syntax().clone())
    }
    Paren::KIND => {
      let node = Paren::cast(node)?;

      Paren::new(node.inner()?).map(|node| node.syntax().clone())
    }
    String::KIND => {
      let node = String::cast(node)?;

      String::new(node.string()?).map(|node| node.syntax().clone())
    }
    Tables::KIND => {
      let node = Tables::cast(node)?;

      let builder = Tables::build();

      let builder = builder.joins(node.joins());

      let builder = builder.tables(node.tables());

      builder.finish().map(|node| node.syntax().clone())
    }
    _ => None,
  }
}
