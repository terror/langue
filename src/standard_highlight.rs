use super::*;

#[derive(Clone, Copy, Debug, EnumString, IntoStaticStr, PartialEq)]
#[strum(serialize_all = "lowercase")]
pub(crate) enum StandardHighlight {
  Comment,
  Decorator,
  Function,
  Keyword,
  Namespace,
  Number,
  Operator,
  Parameter,
  Property,
  Regexp,
  String,
  Type,
  Variable,
}

impl StandardHighlight {
  pub(crate) fn textmate_scope(self) -> &'static str {
    match self {
      Self::Comment => "comment",
      Self::Decorator => "entity.name.function.decorator",
      Self::Function => "entity.name.function",
      Self::Keyword => "keyword.other",
      Self::Namespace => "entity.name.namespace",
      Self::Number => "constant.numeric",
      Self::Operator => "keyword.operator",
      Self::Parameter => "variable.parameter",
      Self::Property => "variable.other.property",
      Self::Regexp => "string.regexp",
      Self::String => "string",
      Self::Type => "entity.name.type",
      Self::Variable => "variable.other",
    }
  }
}
