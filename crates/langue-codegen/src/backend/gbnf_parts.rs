use super::*;

pub(crate) struct GbnfParts {
  pub(crate) empty: bool,
  pub(crate) expression: LarkExpression,
  pub(crate) plus: Option<LarkExpression>,
}

impl GbnfParts {
  pub(crate) fn new(expression: LarkExpression, empty: bool) -> Self {
    Self {
      empty,
      expression,
      plus: None,
    }
  }

  pub(crate) fn optional(self) -> LarkExpression {
    if !self.empty {
      return self.expression;
    }

    if let Some(body) = self.plus {
      return body.repeat("*");
    }

    LarkExpression::choice(&[self.expression, LarkExpression::Empty])
  }
}
