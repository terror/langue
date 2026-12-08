use super::*;

pub(crate) enum MarkdownState<'a> {
  Fence {
    fence: &'a str,
    file: Option<&'a str>,
    formatted: bool,
    info: &'a str,
    line: usize,
    opening: Range<usize>,
  },
  Prose,
}
