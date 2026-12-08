use super::*;

pub(crate) struct GbnfTerminal {
  pub(crate) conflicts: u64,
  pub(crate) first: u64,
  pub(crate) hir: Option<hir::Hir>,
  pub(crate) keywords: Vec<String>,
  pub(crate) text: String,
  pub(crate) variants: Vec<(u64, Vec<usize>)>,
}
