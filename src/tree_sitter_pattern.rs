#[derive(Debug, PartialEq)]
pub(crate) struct TreeSitterPattern<'src> {
  pub(crate) field: Option<&'src str>,
  pub(crate) node: &'src str,
  pub(crate) token: &'src str,
}

impl TreeSitterPattern<'_> {
  pub(crate) fn capture(&self, name: &str) -> String {
    match self.field {
      Some(field) => {
        format!("({} {field}: ({}) @{name})", self.node, self.token)
      }
      None => format!("({} ({}) @{name})", self.node, self.token),
    }
  }
}
