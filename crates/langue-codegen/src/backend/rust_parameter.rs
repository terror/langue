#[derive(Debug, PartialEq)]
pub(crate) struct RustParameter<'src> {
  pub(crate) name: String,
  pub(crate) node: Option<&'src str>,
}

impl RustParameter<'_> {
  pub(crate) fn argument(&self) -> String {
    format!("{}: {}", self.name, self.bound())
  }

  fn bound(&self) -> String {
    match self.node {
      Some(node) => format!("impl Into<{node}>"),
      None => "impl ::langue::Splice".into(),
    }
  }

  pub(crate) fn items(&self) -> String {
    format!("{}: impl IntoIterator<Item = {}>", self.name, self.bound())
  }

  pub(crate) fn splice(&self, value: &str) -> String {
    match self.node {
      Some(node) => {
        format!("::langue::Splice::splice(&Into::<{node}>::into({value}))")
      }
      None => format!("::langue::Splice::splice(&{value})"),
    }
  }
}
