use super::*;

pub(crate) struct Block<'a> {
  pub(crate) content: Range<usize>,
  pub(crate) end: usize,
  pub(crate) file: Option<&'a str>,
  pub(crate) formatted: bool,
  pub(crate) info: &'a str,
  pub(crate) line: usize,
  pub(crate) section: usize,
}

impl Block<'_> {
  pub(crate) fn expectation(&self) -> Option<Section> {
    if self.formatted {
      return Some(Section::Format);
    }

    self.info.parse::<Section>().ok()
  }

  pub(crate) fn name(&self) -> String {
    if self.formatted {
      format!("{} formatted", self.info)
    } else {
      self.info.into()
    }
  }
}
