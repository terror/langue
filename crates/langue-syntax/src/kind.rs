use super::*;

#[derive(Debug)]
pub struct Kind {
  pub builtins: HashSet<String>,
  pub exported: bool,
  pub name: String,
  pub visibility: Visibility,
  pub warn_unused: bool,
}
