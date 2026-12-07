use super::*;

#[derive(Clone, Copy, Debug, Display, EnumString, PartialEq)]
#[strum(serialize_all = "lowercase")]
pub(crate) enum Fixity {
  Left,
  Postfix,
  Prefix,
  Right,
}

impl Fixity {
  pub(crate) fn form(self, rule: &str) -> String {
    match self {
      Self::Left | Self::Right => format!("{rule} operator {rule}"),
      Self::Postfix => format!("{rule} operator"),
      Self::Prefix => format!("operator {rule}"),
    }
  }

  pub(crate) fn operator<'a, 'src>(
    self,
    elements: &'a [Expression<'src>],
    rule: &str,
  ) -> Option<&'a [Expression<'src>]> {
    let recursive = |expression: &Expression| {
      expression
        .reference()
        .is_some_and(|reference| reference.text == rule)
    };

    match (self, elements) {
      (Self::Left | Self::Right, [first, operator @ .., last])
        if !operator.is_empty() && recursive(first) && recursive(last) =>
      {
        Some(operator)
      }
      (Self::Postfix, [first, operator @ ..])
        if recursive(first)
          && operator.last().is_some_and(|last| !recursive(last)) =>
      {
        Some(operator)
      }
      (Self::Prefix, [operator @ .., last])
        if recursive(last)
          && operator.first().is_some_and(|first| !recursive(first)) =>
      {
        Some(operator)
      }
      _ => None,
    }
  }
}
