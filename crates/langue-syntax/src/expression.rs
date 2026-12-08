use super::*;

#[derive(Debug)]
pub enum Expression<'src> {
  Annotated {
    annotations: Vec<Annotation<'src>>,
    expression: Box<Expression<'src>>,
  },
  Choice(Vec<Expression<'src>>),
  Eof(Token<'src>),
  Field {
    expression: Box<Expression<'src>>,
    name: Token<'src>,
  },
  Literal(Token<'src>),
  Name(Token<'src>),
  Repetition {
    expression: Box<Expression<'src>>,
    operator: Token<'src>,
  },
  Sequence(Vec<Expression<'src>>),
}

impl<'src> Expression<'src> {
  pub fn any(&self, f: &impl Fn(&Self) -> bool) -> bool {
    f(self)
      || match self {
        Self::Eof(_) | Self::Literal(_) | Self::Name(_) => false,
        Self::Choice(expressions) | Self::Sequence(expressions) => {
          expressions.iter().any(|expression| expression.any(f))
        }
        Self::Annotated { expression, .. }
        | Self::Field { expression, .. }
        | Self::Repetition { expression, .. } => expression.any(f),
      }
  }

  #[must_use]
  pub fn elements(&self) -> &[Self] {
    match self {
      Self::Sequence(elements) => elements,
      _ => slice::from_ref(self),
    }
  }

  pub(crate) fn fields(&self) -> BTreeSet<&'src str> {
    let mut fields = BTreeSet::new();

    self.walk(&mut |expression| {
      if let Self::Field { name, .. } = expression {
        fields.insert(name.text);
      }
    });

    fields
  }

  #[must_use]
  pub fn immediate(&self) -> Option<Token<'src>> {
    let Self::Annotated {
      annotations,
      expression,
    } = self
    else {
      return None;
    };

    if !annotations.has(AnnotationKind::Immediate) {
      return None;
    }

    match **expression {
      Self::Literal(token) | Self::Name(token) => Some(token),
      _ => None,
    }
  }

  pub(crate) fn leftmost(&self, nullable: &HashSet<&str>) -> Vec<Token<'src>> {
    match self {
      Self::Annotated { expression, .. }
      | Self::Field { expression, .. }
      | Self::Repetition { expression, .. } => expression.leftmost(nullable),
      Self::Eof(_) | Self::Literal(_) => Vec::new(),
      Self::Name(token) => vec![*token],
      Self::Choice(expressions) => expressions
        .iter()
        .flat_map(|expression| expression.leftmost(nullable))
        .collect(),
      Self::Sequence(expressions) => {
        let mut leftmost = Vec::new();

        for expression in expressions {
          leftmost.extend(expression.leftmost(nullable));

          if !expression.nullable(nullable) {
            break;
          }
        }

        leftmost
      }
    }
  }

  #[must_use]
  pub fn nullable(&self, rules: &HashSet<&str>) -> bool {
    match self {
      Self::Eof(_) | Self::Literal(_) => false,
      Self::Name(token) => rules.contains(token.text),
      Self::Choice(expressions) => expressions
        .iter()
        .any(|expression| expression.nullable(rules)),
      Self::Annotated { expression, .. } | Self::Field { expression, .. } => {
        expression.nullable(rules)
      }
      Self::Repetition {
        expression,
        operator,
      } => operator.kind != TokenKind::Plus || expression.nullable(rules),
      Self::Sequence(expressions) => expressions
        .iter()
        .all(|expression| expression.nullable(rules)),
    }
  }

  pub(crate) fn range(&self) -> Range<usize> {
    let mut start = usize::MAX;
    let mut end = 0;

    self.walk(&mut |expression| {
      let (Self::Eof(token)
      | Self::Literal(token)
      | Self::Name(token)
      | Self::Field { name: token, .. }
      | Self::Repetition {
        operator: token, ..
      }) = expression
      else {
        return;
      };

      start = start.min(token.offset);
      end = end.max(token.range().end);
    });

    start..end
  }

  pub(crate) fn reference(&self) -> Option<Token<'src>> {
    match self {
      Self::Annotated { expression, .. } | Self::Field { expression, .. } => {
        expression.reference()
      }
      Self::Name(token) => Some(*token),
      _ => None,
    }
  }

  pub(crate) fn references(&self) -> Vec<Token<'src>> {
    let mut references = Vec::new();

    self.walk(&mut |expression| {
      if let Self::Name(token) = expression {
        references.push(*token);
      }
    });

    references
  }

  pub fn walk<'a>(&'a self, f: &mut impl FnMut(&'a Self)) {
    f(self);

    match self {
      Self::Eof(_) | Self::Literal(_) | Self::Name(_) => {}
      Self::Choice(expressions) | Self::Sequence(expressions) => {
        for expression in expressions {
          expression.walk(f);
        }
      }
      Self::Annotated { expression, .. }
      | Self::Field { expression, .. }
      | Self::Repetition { expression, .. } => {
        expression.walk(f);
      }
    }
  }
}
