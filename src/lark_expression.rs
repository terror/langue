#[derive(Clone, Debug, PartialEq)]
pub(crate) enum LarkExpression {
  Empty,
  Never,
  Text(String),
}

impl LarkExpression {
  pub(crate) fn choice(choices: &[Self]) -> Self {
    let texts = choices
      .iter()
      .filter_map(|choice| match choice {
        Self::Text(text) => Some(text.as_str()),
        Self::Empty | Self::Never => None,
      })
      .collect::<Vec<&str>>();

    let empty = choices.contains(&Self::Empty);

    match (texts.as_slice(), empty) {
      ([], true) => Self::Empty,
      ([], false) => Self::Never,
      (texts, true) => Self::Text(format!("({})?", texts.join(" | "))),
      (texts, false) => Self::Text(format!("({})", texts.join(" | "))),
    }
  }

  pub(crate) fn repeat(self, operator: &str) -> Self {
    match (self, operator) {
      (Self::Text(text), operator) => Self::Text(format!("({text}){operator}")),
      (Self::Never, "+") => Self::Never,
      (Self::Empty | Self::Never, _) => Self::Empty,
    }
  }

  pub(crate) fn sequence(elements: Vec<Self>) -> Self {
    if elements.contains(&Self::Never) {
      return Self::Never;
    }

    let texts = elements
      .into_iter()
      .filter_map(|element| match element {
        Self::Text(text) => Some(text),
        Self::Empty | Self::Never => None,
      })
      .collect::<Vec<String>>();

    if texts.is_empty() {
      Self::Empty
    } else {
      Self::Text(texts.join(" "))
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn text(text: &str) -> LarkExpression {
    LarkExpression::Text(text.into())
  }

  #[test]
  fn choice() {
    #[track_caller]
    fn case(choices: &[LarkExpression], expected: &LarkExpression) {
      assert_eq!(&LarkExpression::choice(choices), expected);
    }

    case(&[LarkExpression::Never], &LarkExpression::Never);
    case(
      &[LarkExpression::Empty, LarkExpression::Never],
      &LarkExpression::Empty,
    );
    case(&[text("a"), LarkExpression::Never], &text("(a)"));
    case(&[text("a"), LarkExpression::Empty], &text("(a)?"));
  }

  #[test]
  fn repeat() {
    #[track_caller]
    fn case(
      expression: LarkExpression,
      operator: &str,
      expected: &LarkExpression,
    ) {
      assert_eq!(&expression.repeat(operator), expected);
    }

    case(text("a"), "*", &text("(a)*"));
    case(LarkExpression::Never, "+", &LarkExpression::Never);
    case(LarkExpression::Never, "*", &LarkExpression::Empty);
    case(LarkExpression::Empty, "+", &LarkExpression::Empty);
  }

  #[test]
  fn sequence() {
    #[track_caller]
    fn case(elements: Vec<LarkExpression>, expected: &LarkExpression) {
      assert_eq!(&LarkExpression::sequence(elements), expected);
    }

    case(
      vec![text("a"), LarkExpression::Never],
      &LarkExpression::Never,
    );
    case(vec![LarkExpression::Empty], &LarkExpression::Empty);
    case(
      vec![text("a"), LarkExpression::Empty, text("b")],
      &text("a b"),
    );
  }
}
