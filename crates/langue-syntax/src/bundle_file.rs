use super::*;

#[derive(Debug)]
pub(crate) struct BundleFile {
  pub(crate) import: Option<Range<usize>>,
  pub(crate) offset: usize,
  pub(crate) path: PathBuf,
  pub(crate) source: String,
}

impl BundleFile {
  fn contains(&self, range: &Range<usize>) -> bool {
    range.start >= self.offset && range.end <= self.offset + self.source.len()
  }

  pub(crate) fn localize(&self, diagnostic: Diagnostic) -> Diagnostic {
    let shift =
      |range: &Range<usize>| range.start - self.offset..range.end - self.offset;

    Diagnostic {
      fixes: diagnostic
        .fixes
        .into_iter()
        .filter(|fix| fix.edits.iter().all(|edit| self.contains(&edit.range)))
        .map(|fix| Fix {
          edits: fix
            .edits
            .into_iter()
            .map(|edit| Edit {
              range: shift(&edit.range),
              text: edit.text,
            })
            .collect(),
          title: fix.title,
        })
        .collect(),
      labels: diagnostic
        .labels
        .into_iter()
        .filter(|label| self.contains(&label.range))
        .map(|label| Label {
          file: None,
          message: label.message,
          range: shift(&label.range),
        })
        .collect(),
      range: shift(&diagnostic.range),
      ..diagnostic
    }
  }
}
