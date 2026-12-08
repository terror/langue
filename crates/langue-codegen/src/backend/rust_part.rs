use super::*;

#[derive(Debug, PartialEq)]
pub(crate) enum RustPart<'src> {
  Literal(String),
  Optional {
    after: Vec<String>,
    before: Vec<String>,
    parameter: RustParameter<'src>,
  },
  Repeated {
    parameter: RustParameter<'src>,
    separator: Option<String>,
  },
  Required(RustParameter<'src>),
}
