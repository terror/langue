pub(crate) struct Heading {
  pub(crate) grammar: Option<usize>,
  pub(crate) level: usize,
  pub(crate) name: String,
  pub(crate) parent: Option<usize>,
  pub(crate) snapshot: bool,
}
