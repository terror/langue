#[derive(Debug, PartialEq)]
pub(crate) struct RustParameter<'src> {
  pub(crate) name: String,
  pub(crate) node: Option<&'src str>,
}
