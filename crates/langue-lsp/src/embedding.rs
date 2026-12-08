use super::*;

#[derive(Clone, Debug)]
pub(crate) struct Embedding {
  pub(crate) embeddings: Embeddings,
  pub(crate) index: Arc<Index>,
  pub(crate) language: String,
  pub(crate) parse: Parse,
  pub(crate) range: Range<usize>,
}

impl Embedding {
  pub(crate) fn shift(&self, diagnostic: Diagnostic) -> Diagnostic {
    let shift = |range: Range<usize>| {
      range.start + self.range.start..range.end + self.range.start
    };

    Diagnostic {
      fixes: diagnostic
        .fixes
        .into_iter()
        .map(|fix| Fix {
          edits: fix
            .edits
            .into_iter()
            .map(|edit| Edit {
              range: shift(edit.range),
              text: edit.text,
            })
            .collect(),
          title: fix.title,
        })
        .collect(),
      labels: diagnostic
        .labels
        .into_iter()
        .map(|label| match label.file {
          Some(_) => label,
          None => Label {
            range: shift(label.range.clone()),
            ..label
          },
        })
        .collect(),
      range: shift(diagnostic.range),
      ..diagnostic
    }
  }
}
