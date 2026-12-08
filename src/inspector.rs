use super::*;

#[cfg(feature = "server")]
pub(crate) struct Inspector(Probe);

#[cfg(not(feature = "server"))]
pub(crate) enum Inspector {}

#[cfg(feature = "server")]
impl Inspector {
  pub(crate) fn completion(
    &self,
    language: &Language,
    offset: usize,
  ) -> Vec<String> {
    self.0.completion(language, offset)
  }

  pub(crate) fn definition(&self, offset: usize) -> Option<Range<usize>> {
    self.0.definition(offset)
  }

  pub(crate) fn highlight(
    &self,
    language: &Language,
    offset: usize,
  ) -> Option<String> {
    self.0.highlight(language, offset)
  }

  pub(crate) fn hover(
    &self,
    language: &Language,
    offset: usize,
  ) -> Option<String> {
    self.0.hover(language, offset)
  }

  #[allow(clippy::unnecessary_wraps)]
  pub(crate) fn new(language: &Language, text: &str) -> Result<Self, String> {
    Ok(Self(Probe::new(language, text)))
  }
}

#[cfg(not(feature = "server"))]
impl Inspector {
  pub(crate) fn completion(&self, _: &Language, _: usize) -> Vec<String> {
    match *self {}
  }

  pub(crate) fn definition(&self, _: usize) -> Option<Range<usize>> {
    match *self {}
  }

  pub(crate) fn highlight(&self, _: &Language, _: usize) -> Option<String> {
    match *self {}
  }

  pub(crate) fn hover(&self, _: &Language, _: usize) -> Option<String> {
    match *self {}
  }

  pub(crate) fn new(_: &Language, _: &str) -> Result<Self, String> {
    Err("editor assertions need the `server` feature".into())
  }
}
