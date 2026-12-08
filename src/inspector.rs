use super::*;

#[cfg(feature = "server")]
pub(crate) struct Inspector {
  file: usize,
  probe: Probe,
}

#[cfg(not(feature = "server"))]
pub(crate) enum Inspector {}

#[cfg(feature = "server")]
impl Inspector {
  pub(crate) fn completion(
    &self,
    language: &Language,
    offset: usize,
  ) -> Vec<String> {
    self.probe.completion(language, self.file, offset)
  }

  pub(crate) fn definition(&self, offset: usize) -> Option<Target> {
    let (file, range) = self.probe.definition(self.file, offset)?;

    Some(Target { file, range })
  }

  pub(crate) fn highlight(
    &self,
    language: &Language,
    offset: usize,
  ) -> Option<String> {
    self.probe.highlight(language, self.file, offset)
  }

  pub(crate) fn hover(
    &self,
    language: &Language,
    offset: usize,
  ) -> Option<String> {
    self.probe.hover(language, self.file, offset)
  }

  pub(crate) fn new(
    language: &Language,
    files: &[(&str, &str)],
    file: usize,
  ) -> Result<Self, String> {
    Ok(Self {
      file,
      probe: Probe::new(language, files)?,
    })
  }
}

#[cfg(not(feature = "server"))]
impl Inspector {
  pub(crate) fn completion(&self, _: &Language, _: usize) -> Vec<String> {
    match *self {}
  }

  pub(crate) fn definition(&self, _: usize) -> Option<Target> {
    match *self {}
  }

  pub(crate) fn highlight(&self, _: &Language, _: usize) -> Option<String> {
    match *self {}
  }

  pub(crate) fn hover(&self, _: &Language, _: usize) -> Option<String> {
    match *self {}
  }

  pub(crate) fn new(
    _: &Language,
    _: &[(&str, &str)],
    _: usize,
  ) -> Result<Self, String> {
    Err("editor assertions need the `server` feature".into())
  }
}
